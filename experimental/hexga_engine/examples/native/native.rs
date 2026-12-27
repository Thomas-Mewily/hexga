//! What the platform does for the app outside of its window, with `Native`: open a link or a file in another app, show a file
//! in its folder, download a file, and the open / save as dialogs. Also on the web.
//!
//! - "Open the website": the hexga website in the web browser (a new tab on the web).
//! - "Open ferris.png in its app": the image in the image viewer of the platform (on the web: in a new tab).
//! - "Download hello.txt": a text file in the download folder, with an increment if it is already there (on the web: the
//!   browser downloads it). "Show it in its folder": selected in the file explorer.
//! - "Open a file...", "Open files...", "Open a folder...": the dialogs of the platform. The app keeps running while one is
//!   open (the bar keeps moving): the answer comes later, asked each frame (`DialogAnswer::take_answer`).
//! - "Save as...": the save as dialog, then the text is written where it says (on the web: downloaded).
//!
//! What happened is written on the right.
//!
//! Run with `cargo run -p hexga_engine --example native`
use hexga_engine::prelude::*;
use std::collections::VecDeque;

const FERRIS: &str = "experimental/hexga_engine/asset/ferris.png";
const WEBSITE: &str = "https://thomas-mewily.github.io/hexga/";
/// The width of a column of buttons, in the world (16 by 9).
const PANEL_WIDTH: float = 5.;
const HELLO: &str = "Hello from hexga!\nWritten by the `native` example.\n";

/// The last things that happened, the newest first.
struct Log {
    lines: VecDeque<String>,
}

impl Log {
    const LEN: usize = 12;

    fn new() -> Self {
        Self { lines: VecDeque::with_capacity(Self::LEN) }
    }

    fn push(&mut self, line: String) {
        info!("{line}");
        if self.lines.len() == Self::LEN {
            self.lines.pop_back();
        }
        self.lines.push_front(line);
    }

    /// `Ok`: `done`. `Err`: what failed.
    fn result(&mut self, what: &str, result: IoResult, done: impl FnOnce() -> String) {
        match result {
            Ok(()) => self.push(done()),
            Err(error) => self.push(format!("{what}: {error}")),
        }
    }

    /// The answer of a dialog, once it is closed.
    fn answer<T>(&mut self, what: &str, answer: &mut DialogAnswer<T>, describe: impl FnOnce(&mut Self, T)) {
        match answer.take_answer() {
            Some(Some(value)) => describe(self, value),
            Some(None) => self.push(format!("{what}: cancelled")),
            None => {}
        }
    }
}

/// `path (N bytes)`, as `Fs` reads it (on the web, the picked files are copied into it).
fn described(path: &Path) -> String {
    match Fs.metadata_at(path) {
        Ok(metadata) => format!("{} ({} bytes)", path.display(), metadata.len()),
        Err(_) => path.display().to_string(),
    }
}

#[hexga_engine::main]
async fn main() {
    CurrentWindow.set_title("Native: open, download, dialogs".to_string());
    wasm_embbed_file!("asset/ferris.png", "experimental/hexga_engine/asset/ferris.png");

    let mut log = Log::new();
    let mut downloaded: Option<PathBuf> = None;
    let mut open_file = DialogAnswer::default();
    let mut open_files = DialogAnswer::default();
    let mut open_dir = DialogAnswer::default();
    let mut save_as = DialogAnswer::default();

    loop {
        AppLoop.next_frame().await;

        // The answers of the dialogs: asked each frame, they come once the dialog is closed.
        log.answer("Open a file", &mut open_file, |log, path: PathBuf| log.push(format!("Picked {}", described(&path))));
        log.answer("Open files", &mut open_files, |log, paths: Vec<PathBuf>| {
            log.push(format!("Picked {} files", paths.len()));
            for path in paths.iter().take(3) {
                log.push(format!("  {}", described(path)));
            }
        });
        log.answer("Open a folder", &mut open_dir, |log, dir: PathBuf| log.push(format!("Picked the folder {}", dir.display())));
        log.answer("Save as", &mut save_as, |log, target: SaveTarget| {
            log.result("Save as", target.write(HELLO.as_bytes()), || format!("Saved to {}", target.path().display()));
        });
        let waiting = open_file.is_waiting() || open_files.is_waiting() || open_dir.is_waiting() || save_as.is_waiting();

        let _focus = Draw.focus(Rect2::ASPECT_16_9);
        let ui = &mut Draw;
        Draw.quad().rect(ui.ui_root()).color(Color::rgb(0.02, 0.025, 0.04));
        let mut columns = ui.ui_container(UiVec::ZERO, UiSeparatorAxis::X);
        {
            let mut left = columns.ui_panel(UiVec::new(UiFloat::value(PANEL_WIDTH), UiFloat::ZERO), UiSeparatorAxis::Y);
            left.ui_title("Native");

            left.ui_add(UiText::caption("Another app"));
            if left.ui_button("Open the website").is_clicked() {
                log.result("Open the website", Native.open_url(WEBSITE), || format!("Opened {WEBSITE}"));
            }
            if left.ui_button("Open ferris.png in its app").is_clicked() {
                log.result("Open ferris.png", Native.open(FERRIS), || "Opened ferris.png".to_owned());
            }

            left.ui_separator();
            left.ui_add(UiText::caption("Download"));
            if left.ui_button("Download hello.txt").is_clicked() {
                match Native.download("hello.txt").and_then(|target| target.write(HELLO.as_bytes()).map(|()| target)) {
                    Ok(target) => {
                        log.push(format!("Downloaded {}", target.path().display()));
                        downloaded = Some(target.path().to_path_buf());
                    }
                    Err(error) => log.push(format!("Download: {error}")),
                }
            }
            if let Some(path) = &downloaded && left.ui_button("Show it in its folder").is_clicked() {
                log.result("Show it in its folder", Native.reveal(path), || format!("Shown {}", path.display()));
            }
            if left.ui_button("Open the download folder").is_clicked() {
                match Native.download_dir() {
                    Some(dir) => log.result("Open the download folder", Native.open(&dir), || format!("Opened {}", dir.display())),
                    None => log.push("No download folder: the browser chooses".to_owned()),
                }
            }
        }
        {
            let mut middle = columns.ui_panel(UiVec::new(UiFloat::value(PANEL_WIDTH), UiFloat::ZERO), UiSeparatorAxis::Y);
            middle.ui_title("Dialogs");
            // One dialog at a time.
            if middle.ui_button("Open a file...").is_clicked() && !waiting {
                open_file = Native.open_file(FileDialog::new().with_title("Pick a file").with_filter("Images", ["png", "jpg", "gif", "bmp"]).with_filter("Every file", ["*"]));
            }
            if middle.ui_button("Open files...").is_clicked() && !waiting {
                open_files = Native.open_files(FileDialog::new().with_title("Pick files"));
            }
            if middle.ui_button("Open a folder...").is_clicked() && !waiting {
                open_dir = Native.open_dir(FileDialog::new().with_title("Pick a folder"));
            }
            if middle.ui_button("Save as...").is_clicked() && !waiting {
                save_as = Native.save_file(FileDialog::new().with_title("Save the text").with_file_name("hello.txt").with_filter("Text", ["txt"]));
            }
            // Moves while a dialog is open: the app keeps running.
            let time = Time::since_launch().secs();
            middle.ui_add(UiProgressBar::new(time.fract()));
            middle.ui_add(UiText::caption(if waiting { "A dialog is open: the app keeps running" } else { "No dialog open" }));
        }
        {
            let mut right = columns.ui_container(UiVec::ZERO, UiSeparatorAxis::Y);
            right.ui_title("What happened");
            if log.lines.is_empty() {
                right.ui_add(UiText::caption("Click a button."));
            }
            for line in &log.lines {
                right.ui_text(line);
            }
        }
    }
}
