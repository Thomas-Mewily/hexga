use crate::{DEFAULT_LEVEL, Enable, Level, LogFragment, LogLevel, LoggableDyn, Logger, Metadata, Record, SetEnable};
use std::{
    collections::HashMap,
    fmt,
    fs::{File, OpenOptions},
    io::Write,
    ops::DerefMut,
    path::PathBuf,
    sync::{LazyLock, OnceLock},
};
use hexga_singleton::{
    SingletonOnceRw, SingletonOptionMutex,
    NotInitErrorOr,
    traits::{SingletonOnceable, SingletonOptionable},
};

/// Startup settings for the built-in logger.
#[derive(Clone, Debug)]
pub struct LogConfig
{
    enabled: bool,
    level: LogLevel,
    targets: HashMap<String, LogLevel>,
    file_path: Option<PathBuf>,
}

impl Default for LogConfig
{
    fn default() -> Self
    {
        Self {
            enabled: true,
            level: DEFAULT_LEVEL,
            targets: HashMap::new(),
            file_path: None,
        }
    }
}

impl LogConfig
{
    /// Also append log messages to this file, creating its parent directories.
    pub fn file_path(mut self, path: impl Into<PathBuf>) -> Self
    {
        self.file_path = Some(path.into());
        self
    }

    /// Overrides the build's default threshold.
    pub fn filter_level(mut self, level: impl Into<LogLevel>) -> Self
    {
        self.level = level.into();
        self
    }

    /// Sets a target prefix's threshold. The longest matching prefix wins.
    /// `LogLevel::None` disables the matching target.
    pub fn filter_module(mut self, target: impl Into<String>, level: LogLevel) -> Self
    {
        self.targets.insert(target.into(), level);
        self
    }

    /// Sets a target prefix's threshold. The longest matching prefix wins.
    /// `LogLevel::None` disables the matching target.
    pub fn filter_modules(mut self, target_and_level: impl Iterator<Item = (impl Into<String>, LogLevel)>) -> Self
    {
        for (target, level) in target_and_level
        {
            self.targets.insert(target.into(), level);
        }
        self
    }

    pub fn parse_env(self) -> Self
    {
        match std::env::var("RUST_LOG")
        {
            Ok(filters) => self.parse_filters(&filters),
            Err(_) => self,
        }
    }

    /// Applies comma separated level and target rules from a `RUST_LOG` string.
    pub fn parse_filters(mut self, filters: &str) -> Self
    {
        for directive in filters.split(',').map(str::trim).filter(|directive| !directive.is_empty())
        {
            if let Some((target, level)) = directive.split_once('=')
            {
                let target = target.trim();
                let level = level.trim();
                if !target.is_empty()
                {
                    if level.eq_ignore_ascii_case("off")
                    {
                        self = self.filter_module(target, LogLevel::None);
                    }
                    else if let Ok(level) = level.parse::<Level>()
                    {
                        self = self.filter_module(target, level.into());
                    }
                }
            }
            else if directive.eq_ignore_ascii_case("off")
            {
                self.enabled = false;
            }
            else if let Ok(level) = directive.parse::<Level>()
            {
                self.enabled = true;
                self.level = level.into();
            }
            else if !directive.contains('/') && !directive.contains(char::is_whitespace)
            {
                self = self.filter_module(directive, LogLevel::Trace);
            }
        }
        self
    }

    /// Installs these settings if the Hexga logger has yet to initialize.
    pub fn try_init(self) -> Result<(), InitError>
    {
        let mut installed = false;
        let _ = ACTIVE.init_from_fn(|| {
            installed = true;
            Active::configured(self)
        });
        if !installed
        {
            return Err(InitError);
        }
        register_facade();
        update_max_level(&active());
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InitError;

impl fmt::Display for InitError
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { f.write_str("the Hexga logger is already initialized") }
}

impl std::error::Error for InitError {}

/// The logger in use: `None` until its first use (or [`LogConfig::try_init`], [`set_logger`]).
static ACTIVE: SingletonOptionMutex<Active> = SingletonOptionMutex::uninit();
/// The settings of the logger created on its first use ([`Log::init_if_needed_with`]).
static FALLBACK: SingletonOnceRw<LogConfig> = SingletonOnceRw::uninit();

/// The logger is created ([`ACTIVE`] is initialized).
fn is_created() -> bool { !matches!(ACTIVE.try_get_mut(), Err(NotInitErrorOr::NotInit)) }

struct Active
{
    logger: Box<dyn Logger + Send>,
    targets: HashMap<String, LogLevel>,
    /// The file the logger also writes to: only if it could be opened.
    file_path: Option<PathBuf>,
}

impl Active
{
    fn configured(config: LogConfig) -> Self
    {
        let file = config.file_path.and_then(|path| {
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent).ok()?;
            }
            let file = OpenOptions::new().create(true).append(true).open(&path).ok()?;
            Some((file, path))
        });
        let (file, file_path) = file.unzip();
        Self {
            logger: Box::new(DefaultLogger {
                enabled: config.enabled,
                level: config.level,
                output: LazyLock::new(output::Output::new),
                file,
            }),
            targets: config.targets,
            file_path,
        }
    }

    fn allows(&self, lvl: LogLevel, target: &str) -> bool
    {
        if lvl == LogLevel::None
        {
            return false;
        }

        let target_level = self
            .targets
            .iter()
            .filter(|(prefix, _)| target.starts_with(prefix.as_str()))
            .max_by_key(|(prefix, _)| prefix.len());
        match target_level
        {
            Some((_, level)) => self.logger.is_enable() && *level != LogLevel::None && lvl <= *level,
            None => self.logger.should_log(lvl),
        }
    }

    /// The most verbose level allowed for some target.
    fn max_level(&self) -> log::LevelFilter
    {
        let targets = self.targets.values().copied().filter(|level| self.logger.is_enable() && *level != LogLevel::None);
        [LogLevel::Trace, LogLevel::Debug, LogLevel::Info, LogLevel::Warn, LogLevel::Error]
            .into_iter()
            .find(|level| self.logger.should_log(*level) || targets.clone().any(|target| *level <= target))
            .and_then(|level| Level::try_from(level).ok())
            .map_or(log::LevelFilter::Off, |level| level.to_level_filter())
    }
}

/// The logger in use, created on its first use from [`FALLBACK`] (else the environment).
#[track_caller]
fn active() -> impl DerefMut<Target = Active>
{
    register_facade();
    let created = ACTIVE.init_from_fn(|| {
        let config = FALLBACK.try_get().ok().cloned().unwrap_or_else(|| LogConfig::default().parse_env());
        let active = Active::configured(config);
        update_max_level(&active);
        active
    });
    match created
    {
        Ok(active) => active,
        // A logger panicked while logging: the next ones can't use it.
        Err(_) => panic!("the Hexga logger is poisoned"),
    }
}

/// A zero-sized handle to the process-wide logger.
#[derive(Clone, Copy, Debug, Default)]
pub struct Log;

impl Log
{
    /// Registers the logging facade. The default logger is created on demand.
    pub fn init_if_needed(self) { register_facade(); }

    /// Supplies the settings of the logger for its first use: ignored if it is already created.
    pub fn init_if_needed_with(self, configure: impl FnOnce() -> LogConfig)
    {
        // Not locked while `configure` runs: it can log.
        if !is_created()
        {
            let _ = FALLBACK.init_from_fn(configure);
        }
        register_facade();
    }

    /// The file the logger also writes to (see [`LogConfig::file_path`]).
    ///
    /// `None` if there is none, if it couldn't be opened, or if the logger was replaced (see [`set_logger`]).
    pub fn file_path(self) -> Option<PathBuf> { active().file_path.clone() }
}

impl LoggableDyn for Log
{
    fn log_fragment(&mut self, lvl: LogLevel, msg: LogFragment<'_>)
    {
        if lvl != LogLevel::None
        {
            let msg = prefix_message(msg);
            active().logger.log_fragment(lvl, msg);
        }
    }
}

impl Enable for Log
{
    fn is_enable(&self) -> bool { active().logger.is_enable() }
}

impl SetEnable for Log
{
    fn set_enable(&mut self, enable: bool)
    {
        let mut active = active();
        active.logger.set_enable(enable);
        update_max_level(&active);
    }
}

impl Logger for Log
{
    fn level(&self) -> LogLevel { active().logger.level() }

    fn set_level(&mut self, lvl: LogLevel)
    {
        let mut active = active();
        active.logger.set_level(lvl);
        update_max_level(&active);
    }

    fn should_log(&self, lvl: LogLevel) -> bool { lvl != LogLevel::None && active().logger.should_log(lvl) }
}

/// Replaces the active logger with an application-provided sink.
pub fn set_logger(logger: impl Logger + Send + 'static)
{
    let replacement = Active {
        logger: Box::new(logger),
        targets: HashMap::new(),
        file_path: None,
    };
    let old = ACTIVE.replace(Some(replacement)).ok().flatten();
    // Dropped unlocked: its drop can log.
    drop(old);
    register_facade();
    update_max_level(&active());
}

pub fn set_enabled(enable: bool) { Log.set_enable(enable); }

/// Sets the current threshold.
pub fn set_level(lvl: LogLevel) { Log.set_level(lvl); }

static LOG_HOOK: OnceLock<fn(LogLevel, &str, &str)> = OnceLock::new();

/// Installs a callback for messages accepted by the logger. The first callback wins.
pub fn set_log_hook(hook: fn(LogLevel, &str, &str)) -> bool { LOG_HOOK.set(hook).is_ok() }

#[doc(hidden)]
pub fn log_lazy(lvl: impl Into<LogLevel>, target: &str, f: impl FnOnce() -> String)
{
    let lvl = lvl.into();
    if !active().allows(lvl, target)
    {
        return;
    }

    // Formatting can run user code, so release the logger lock first.
    let msg = prefix_message(LogFragment::Owned(f()));
    if let Some(hook) = LOG_HOOK.get() { hook(lvl, target, &msg.to_string()); }

    let mut active = active();
    if active.allows(lvl, target)
    {
        active.logger.log_fragment(lvl, msg);
    }
}

fn prefix_message(msg: LogFragment<'_>) -> LogFragment<'_>
{
    match crate::prefix::current_prefix()
    {
        Some(prefix) => LogFragment::Owned(format!("[{prefix}] {msg}")),
        None => msg,
    }
}

struct Facade;

/// If the logger of the `log` crate is the one of Hexga.
static REGISTERED: OnceLock<bool> = OnceLock::new();

fn register_facade()
{
    static FACADE: Facade = Facade;
    REGISTERED.get_or_init(|| {
        let registered = log::set_logger(&FACADE).is_ok();
        if registered
        {
            // Until the logger is created, by the first message: see `update_max_level`.
            log::set_max_level(log::LevelFilter::Trace);
        }
        registered
    });
}

/// Tells the `log` crate the most verbose level that can be logged: the messages below it are skipped where they are logged, without
/// making their arguments (ex: `wgpu` allocates a string for the trace of each command).
fn update_max_level(active: &Active)
{
    if REGISTERED.get() == Some(&true)
    {
        log::set_max_level(active.max_level());
    }
}

impl log::Log for Facade
{
    fn enabled(&self, metadata: &Metadata<'_>) -> bool { active().allows(metadata.level().into(), metadata.target()) }

    fn log(&self, record: &Record<'_>)
    {
        // `tracing` logs span activity under `tracing::span`, even for spans from winit.
        // Use the originating module so target filters such as `winit=off` still apply.
        let target = if record.target().starts_with("tracing::span")
        {
            record.module_path().unwrap_or(record.target())
        }
        else
        {
            record.target()
        };
        log_lazy(record.level(), target, || record.args().to_string());
    }

    fn flush(&self) {}
}

struct DefaultLogger
{
    enabled: bool,
    level: LogLevel,
    output: LazyLock<output::Output>,
    file: Option<File>,
}

impl LoggableDyn for DefaultLogger
{
    fn log_fragment(&mut self, lvl: LogLevel, msg: LogFragment<'_>)
    {
        if lvl != LogLevel::None
        {
            self.output.write(msg.as_ref(), lvl);
            if let Some(file) = &mut self.file {
                let _ = writeln!(file, "[{lvl:?}] {msg}");
            }
        }
    }
}

impl Enable for DefaultLogger
{
    fn is_enable(&self) -> bool { self.enabled }
}

impl SetEnable for DefaultLogger
{
    fn set_enable(&mut self, enable: bool) { self.enabled = enable; }
}

impl Logger for DefaultLogger
{
    fn level(&self) -> LogLevel { self.level }
    fn set_level(&mut self, lvl: LogLevel) { self.level = lvl; }
}

#[cfg(all(feature = "log_env", not(all(target_arch = "wasm32", target_os = "unknown"))))]
mod output
{
    use crate::{LogLevel, Record};
    use log::Log;
    use std::io::Write;

    pub(super) struct Output(env_logger::Logger);

    impl Output
    {
        pub(super) fn new() -> Self
        {
            Self(
                env_logger::Builder::new()
                    .filter_level(log::LevelFilter::Trace)
                    .format(|buf, record| writeln!(buf, "{}", record.args()))
                    .build(),
            )
        }

        pub(super) fn write(&self, msg: &str, lvl: LogLevel)
        {
            if let Ok(level) = lvl.try_into()
            {
                self.0.log(&Record::builder().level(level).args(format_args!("{msg}")).build());
            }
        }
    }
}

#[cfg(all(feature = "log_env", target_arch = "wasm32", target_os = "unknown"))]
mod output
{
    use crate::LogLevel;
    use web_sys::console;

    pub(super) struct Output;

    impl Output
    {
        pub(super) fn new() -> Self { Self }

        pub(super) fn write(&self, msg: &str, lvl: LogLevel)
        {
            let msg = msg.into();
            match lvl
            {
                LogLevel::Error => console::error_1(&msg),
                LogLevel::Warn => console::warn_1(&msg),
                LogLevel::Info => console::info_1(&msg),
                LogLevel::Debug | LogLevel::Trace => console::debug_1(&msg),
                LogLevel::None =>
                {}
            }
        }
    }
}

#[cfg(not(feature = "log_env"))]
mod output
{
    use crate::LogLevel;
    use std::io::{Write, stdout};

    pub(super) struct Output;

    impl Output
    {
        pub(super) fn new() -> Self { Self }

        pub(super) fn write(&self, msg: &str, _lvl: LogLevel) { let _ = writeln!(stdout().lock(), "{msg}"); }
    }
}

#[cfg(test)]
mod tests
{
    use super::*;
    use crate::{EnableExt, LoggableExt, LoggableLazy, LoggableLazyExt, ScopeWith, SetEnableExt};
    use std::sync::Arc;

    type Messages = Arc<std::sync::Mutex<Vec<(String, LogLevel)>>>;

    struct Capture
    {
        enabled: bool,
        level: LogLevel,
        messages: Messages,
    }

    impl LoggableDyn for Capture
    {
        fn log_fragment(&mut self, lvl: LogLevel, msg: LogFragment<'_>) { self.messages.lock().unwrap().push((msg.into_owned(), lvl)); }
    }

    impl Enable for Capture
    {
        fn is_enable(&self) -> bool { self.enabled }
    }

    impl SetEnable for Capture
    {
        fn set_enable(&mut self, enable: bool) { self.enabled = enable; }
    }

    impl Logger for Capture
    {
        fn level(&self) -> LogLevel { self.level }
        fn set_level(&mut self, lvl: LogLevel) { self.level = lvl; }
    }

    fn should_not_format() -> &'static str
    {
        panic!("a filtered log evaluated its message");
    }

    struct Unformatted;

    impl fmt::Display for Unformatted
    {
        fn fmt(&self, _: &mut fmt::Formatter<'_>) -> fmt::Result
        {
            panic!("a filtered log formatted its message");
        }
    }

    #[test]
    fn configured_file_receives_messages()
    {
        let timestamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
        let directory = std::env::temp_dir().join(format!("hexga-log-{}-{timestamp}", std::process::id()));
        let path = directory.join("logs/app.log");
        let mut logger = Active::configured(LogConfig::default().file_path(&path));
        assert_eq!(logger.file_path.as_deref(), Some(path.as_path()));
        logger.logger.log_fragment(LogLevel::Error, "diagnostic marker".into());
        drop(logger);

        assert_eq!(std::fs::read_to_string(path).unwrap(), "[Error] diagnostic marker\n");
        std::fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn default_level_matches_the_build()
    {
        let expected = if cfg!(debug_assertions)
        {
            LogLevel::Debug
        }
        else
        {
            LogLevel::Error
        };
        assert_eq!(LogConfig::default().level, expected);
        let logger = Active::configured(LogConfig::default());
        assert!(logger.logger.is_enable());
        assert_eq!(logger.logger.level(), expected);
    }

    #[test]
    fn level_override_and_enabled_state_are_independent()
    {
        let config = LogConfig::default().parse_filters("off");
        assert_eq!(config.level, DEFAULT_LEVEL);
        let logger = Active::configured(config.filter_level(Level::Info));
        assert!(!logger.logger.is_enable());
        assert_eq!(logger.logger.level(), LogLevel::Info);
    }

    #[test]
    fn longest_matching_filter_wins()
    {
        let logger = Active::configured(LogConfig::default().parse_filters("error, app=info, app=debug, app::noisy=off, app::worker"));
        assert!(!logger.allows(LogLevel::Warn, "other"));
        assert!(logger.allows(LogLevel::Debug, "app"));
        assert!(!logger.allows(LogLevel::Error, "app::noisy::task"));
        assert!(logger.allows(LogLevel::Trace, "app::worker"));

        let unfiltered = Active::configured(LogConfig::default().filter_level(LogLevel::None));
        assert!(unfiltered.allows(LogLevel::Trace, "app"));
        assert!(!unfiltered.allows(LogLevel::None, "app"));
    }

    #[test]
    fn max_level_covers_every_target()
    {
        let max_level = |filters: &str| Active::configured(LogConfig::default().parse_filters(filters)).max_level();
        assert_eq!(max_level("warn"), log::LevelFilter::Warn);
        assert_eq!(max_level("error, app=debug"), log::LevelFilter::Debug);
        assert_eq!(max_level("info, app=off"), log::LevelFilter::Info);
        assert_eq!(max_level("error, app"), log::LevelFilter::Trace);
        assert_eq!(max_level("off"), log::LevelFilter::Off);
        assert_eq!(Active::configured(LogConfig::default().filter_level(LogLevel::None)).max_level(), log::LevelFilter::Trace);
    }

    #[test]
    fn initializes_on_first_use_and_checks_custom_logger_before_formatting()
    {
        Log.init_if_needed_with(|| LogConfig::default().filter_level(LogLevel::Warn));
        assert!(!is_created());
        crate::trace!("{}", should_not_format());
        assert!(is_created());
        assert_eq!(LogConfig::default().try_init(), Err(InitError));

        let messages = Messages::default();
        set_logger(Capture {
            enabled: true,
            level: LogLevel::Warn,
            messages: messages.clone(),
        });
        crate::debug!("{}", should_not_format());
        assert_eq!(log::max_level(), log::LevelFilter::Warn);
        set_enabled(false);
        assert_eq!(log::max_level(), log::LevelFilter::Off);
        log::error!("{}", should_not_format());
        crate::error!("{}", should_not_format());
        set_enabled(true);

        set_level(LogLevel::Debug);
        Log.scope_fn_with(42, |_| crate::debug!("hexga"));
        set_level(LogLevel::Warn);
        crate::debug!("{}", should_not_format());
        assert_eq!(log::max_level(), log::LevelFilter::Warn);
        log::debug!("{}", should_not_format());
        log::warn!("facade");

        let mut handle = Log;
        assert_eq!(std::mem::size_of_val(&handle), 0);
        assert!(handle.is_enable());
        assert_eq!(handle.level(), LogLevel::Warn);
        handle.disable();
        assert!(Log.is_disable());
        handle.error(Unformatted);
        handle.lazy_error(should_not_format);
        handle.enable();
        handle.set_level(LogLevel::Info);
        assert_eq!(Log.level(), LogLevel::Info);
        handle.debug(Unformatted);
        handle.lazy_debug(should_not_format);
        Log.scope_fn_with("proxy", |_| handle.lazy_info(|| 42));
        handle.info(7);
        let borrowed = String::from("borrowed");
        handle.lazy_log_fragment(LogLevel::Info, || LogFragment::Borrowed(&borrowed));
        handle.lazy_log(LogLevel::None, should_not_format);
        handle.log_fragment(LogLevel::None, LogFragment::Borrowed("ignored"));
        handle.set_level(LogLevel::Warn);
        assert_eq!(Log.level(), LogLevel::Warn);

        let mut local = Capture {
            enabled: false,
            level: LogLevel::Info,
            messages: messages.clone(),
        };
        local.lazy_log_fragment(LogLevel::Error, || should_not_format().into());
        local.set_enable(true);
        local.lazy_log_fragment(LogLevel::Debug, || should_not_format().into());
        local.lazy_log_fragment(LogLevel::Info, || "local".into());

        assert_eq!(
            *messages.lock().unwrap(),
            [
                ("[42] hexga".into(), LogLevel::Debug),
                ("facade".into(), LogLevel::Warn),
                ("[proxy] 42".into(), LogLevel::Info),
                ("7".into(), LogLevel::Info),
                ("borrowed".into(), LogLevel::Info),
                ("local".into(), LogLevel::Info),
            ]
        );
    }
}
