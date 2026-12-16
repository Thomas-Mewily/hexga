
When to update

accumulate min delta time (1/60 min) and max also ?
at every draw

struct UpdatePolicy
{
    before_draw: bool,
    min: DeltaTime,
    max: DeltaTime,
}


the app context handle how many time have elapsed since the last update.



todo fix

/// How often the app is updated ([`AppFlow::Update`]), when the event loop is about to wait for new events.
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize), serde(rename_all = "snake_case"))]
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub enum UpdateRate {
    /// Once per drawn frame, between two frames.
    #[default]
    EveryFrame,
    /// At most this many times per second (`0` or less: never).
    PerSecond(f64),
    /// Each time the event loop is about to wait: with [`AppControlFlow::Poll`], as often as possible (many times per
    /// frame).
    Unlimited,
}




Todo fix/merge UpdateRate with

pub enum AppControlFlow {
    /// The app is updated at its [`EventLoopParam::update_rate`], even without any event: the thread is only suspended until
    /// the next update. With [`UpdateRate::unlimited`], a new iteration begins immediately.
    #[default]
    Poll,

    /// When the current loop iteration finishes, suspend the thread until another event arrives.
    Wait,
}