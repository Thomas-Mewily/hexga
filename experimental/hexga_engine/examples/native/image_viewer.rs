//! An image viewer, with `Native`: open an image with the dialog of the platform (drop it on the window, paste it), change it, save it
//! in another format, download it, open it in another app. Also on the web.
//!
//! - O, "Open...": pick an image (png, jpg, gif, bmp, webp, ico).
//! - Drop an image file on the window: opens it. On the web, the browser gives its content: it is copied in the file system in
//!   memory (see `DroppedFile::path`).
//! - I, "Invert the colors": a change, to have something to save.
//! - S, "Save as...": where to save it. Its format is the extension of the file: `.png`, `.jpg`, `.bmp`... (`SaveTarget::save`).
//! - D, "Download": as a png, in the download folder (on the web: the browser downloads it).
//! - Ctrl + C, "Copy": the image in the clipboard, to paste it in another app. Ctrl + V, "Paste": an image copied in another app, a
//!   screenshot... (not on the web: the browser doesn't give it).
//! - E, "Open in its app": the file in the image viewer of the platform (on the web: in a new tab). Without the changes: save
//!   them first, the saved file is the one opened then.
//!
//! Run with `cargo run -p hexga_engine --example image_viewer`
use hexga_engine::event_loop::app::{ClipboardEvent, FileEvent};
use hexga_engine::prelude::*;

const START: &str = "experimental/hexga_engine/asset/ferris.png";
const EXTENSIONS: [&str; 7] = ["png", "jpg", "jpeg", "gif", "bmp", "webp", "ico"];
/// The world: 16 by 9, the buttons on the left, the image on the right.
const WORLD: Rect2 = Rect2::ASPECT_16_9;
const PANEL_WIDTH: float = 5.;
const MARGIN: float = 0.4;

/// The image shown, and where it comes from.
struct Viewer {
    image: Image,
    texture: Texture,
    /// The file shown: the opened one, or the last saved one.
    path: PathBuf,
    /// Changed since it was opened or saved.
    changed: bool,
}

impl Viewer {
    fn open(path: &Path) -> FileResult<Self> {
        let image = Image::load(path)?;
        Ok(Self { texture: Texture::from(&image), image, path: path.to_path_buf(), changed: false })
    }

    /// An image from the clipboard: it has no file.
    fn paste(image: Image) -> Self {
        Self { texture: Texture::from(&image), image, path: PathBuf::from("pasted.png"), changed: true }
    }

    fn invert(&mut self) {
        for pixel in self.image.pixels_mut() {
            (pixel.r, pixel.g, pixel.b) = (255 - pixel.r, 255 - pixel.g, 255 - pixel.b);
        }
        self.texture = Texture::from(&self.image);
        self.changed = true;
    }

    /// The name to save it with: the one of its file, in another format.
    fn file_name(&self, extension: &str) -> String {
        let stem = self.path.file_stem().map(|stem| stem.to_string_lossy()).unwrap_or_default();
        format!("{stem}.{extension}")
    }

    /// The largest rectangle with the proportions of the image, centered in `area`.
    fn fit(&self, area: Rect2) -> Rect2 {
        let size = self.image.size().to_float().max(Vec2::ONE);
        let scale = (area.size.x / size.x).min(area.size.y / size.y);
        let fitted = size * scale;
        Rect2::new(area.pos + (area.size - fitted) / 2., fitted)
    }
}

/// The name of the file: the paths are too long for the panel.
fn name(path: &Path) -> std::borrow::Cow<'_, str> {
    path.file_name().map_or_else(|| path.to_string_lossy(), |name| name.to_string_lossy())
}

#[hexga_engine::main]
async fn main() {
    CurrentWindow.set_title("Native: image viewer".to_string());
    wasm_embbed_file!("asset/ferris.png", "experimental/hexga_engine/asset/ferris.png");

    let mut viewer = Viewer::open(Path::new(START)).expect("failed to read ferris");
    let mut status = format!("Opened {}", name(Path::new(START)));
    let mut open: DialogAnswer<PathBuf> = DialogAnswer::default();
    let mut save_as: DialogAnswer<SaveTarget> = DialogAnswer::default();
    // Files dragged over the window: whether one is an image.
    let mut hovered: Option<bool> = None;

    loop {
        let frame = AppLoop.next_frame().await;

        // A dropped file, or the answer of a dialog: the image to show.
        let mut to_open = None;
        let (mut do_copy, mut pasted) = (false, None);
        for event in &frame.events {
            match event {
                AppEventAction::File(FileEvent::Drop(file)) => {
                    to_open = to_open.or_else(|| Some(file.path.clone()));
                    hovered = None;
                }
                AppEventAction::File(FileEvent::Hover(file)) => hovered = Some(hovered == Some(true) || file.mime.starts_with("image/")),
                AppEventAction::File(FileEvent::HoveredCancel) => hovered = None,
                AppEventAction::Clipboard(ClipboardEvent::Copy) => do_copy = true,
                AppEventAction::Clipboard(ClipboardEvent::PasteImage(image)) => pasted = Some(image.clone()),
                _ => {}
            }
        }
        match open.take_answer() {
            Some(Some(path)) => to_open = Some(path),
            Some(None) => status = "Open: cancelled".to_owned(),
            None => {}
        }
        if let Some(path) = to_open {
            match Viewer::open(&path) {
                Ok(opened) => {
                    status = format!("Opened {}", name(&path));
                    viewer = opened;
                }
                Err(error) => status = format!("Can't open {}: {error}", name(&path)),
            }
        }
        match save_as.take_answer() {
            Some(Some(target)) => match target.save(&viewer.image) {
                Ok(()) => {
                    status = format!("Saved to {}", name(target.path()));
                    // On the web, the browser has it: the file shown stays the opened one.
                    if target.path().is_absolute() {
                        viewer.path = target.path().to_path_buf();
                        viewer.changed = false;
                    }
                }
                Err(error) => status = format!("Save as: {error}"),
            },
            Some(None) => status = "Save as: cancelled".to_owned(),
            None => {}
        }
        let waiting = open.is_waiting() || save_as.is_waiting();

        let focused = Draw.focus(WORLD);
        let ui = &mut Draw;
        Draw.quad().rect(ui.ui_root()).color(Color::rgb(0.03, 0.03, 0.04));

        let (mut do_open, mut do_invert, mut do_save, mut do_download, mut do_external) =
            (Input.is_pressed(KeyCode::O), Input.is_pressed(KeyCode::I), Input.is_pressed(KeyCode::S), Input.is_pressed(KeyCode::D), Input.is_pressed(KeyCode::E));
        {
            let mut panel = ui.ui_panel(UiVec::new(UiFloat::value(PANEL_WIDTH), UiFloat::ZERO), UiSeparatorAxis::Y);
            panel.ui_title("Image viewer");
            do_open |= panel.ui_button("Open... (O)").is_clicked();
            do_invert |= panel.ui_button("Invert the colors (I)").is_clicked();
            do_save |= panel.ui_button("Save as... (S)").is_clicked();
            do_download |= panel.ui_button("Download (D)").is_clicked();
            do_external |= panel.ui_button("Open in its app (E)").is_clicked();
            do_copy |= panel.ui_button("Copy (Ctrl + C)").is_clicked();
            if panel.ui_button("Paste (Ctrl + V)").is_clicked() {
                pasted = Native.get_clipboard_image();
                if pasted.is_none() {
                    status = "Paste: no image in the clipboard".to_owned();
                }
            }
            panel.ui_separator();
            let size = viewer.image.size();
            panel.ui_text(ui_format!("{}{}", name(&viewer.path), if viewer.changed { " (changed)" } else { "" }));
            panel.ui_add(UiText::caption(ui_format!("{} x {} pixels", size.x, size.y)));
            let hint = match (waiting, hovered) {
                (true, _) => "A dialog is open",
                (false, Some(true)) => "Drop it to open it",
                (false, Some(false)) => "Not an image",
                (false, None) => "Or drop an image on the window",
            };
            panel.ui_add(UiText::caption(hint));
            panel.ui_separator();
            panel.ui_add(UiText::caption(status.as_str()));
        }

        // One dialog at a time.
        if do_open && !waiting {
            open = Native.open_file(FileDialog::new().with_title("Open an image").with_filter("Images", EXTENSIONS));
        }
        if do_invert {
            viewer.invert();
        }
        if do_save && !waiting {
            let mut dialog = FileDialog::new().with_title("Save the image").with_file_name(viewer.file_name("png"));
            for extension in ["png", "jpg", "bmp", "gif", "webp"] {
                dialog = dialog.with_filter(extension.to_uppercase(), [extension]);
            }
            save_as = Native.save_file(dialog);
        }
        if do_copy {
            status = match Native.set_clipboard_image(&viewer.image) {
                Ok(()) => "Copied".to_owned(),
                Err(error) => format!("Copy: {error}"),
            };
        }
        if let Some(image) = pasted {
            viewer = Viewer::paste(image);
            status = "Pasted".to_owned();
        }
        if do_download {
            let saved = Native.download(viewer.file_name("png")).map_err(FileError::new).and_then(|target| target.save(&viewer.image).map(|()| target));
            status = match saved {
                Ok(target) => format!("Downloaded {}", name(target.path())),
                Err(error) => format!("Download: {error}"),
            };
        }
        if do_external {
            status = match Native.open(&viewer.path) {
                Ok(()) => format!("Opened {} in its app", name(&viewer.path)),
                Err(error) => format!("Open in its app: {error}"),
            };
        }

        // The image, on the right of the buttons, on a checkerboard for its transparent pixels.
        let area = rect2(WORLD.pos.x + PANEL_WIDTH + MARGIN, WORLD.pos.y + MARGIN, WORLD.size.x - PANEL_WIDTH - 2. * MARGIN, WORLD.size.y - 2. * MARGIN);
        let rect = viewer.fit(area);
        let cell = 0.25;
        let (columns, rows) = ((rect.size.x / cell).ceil() as int, (rect.size.y / cell).ceil() as int);
        for y in 0..rows {
            for x in 0..columns {
                let shade = if (x + y) % 2 == 0 { 0.35 } else { 0.25 };
                let pos = rect.pos + vec2(x as float, y as float) * cell;
                let size = (rect.pos + rect.size - pos).min(Vec2::splat(cell));
                Draw.quad().pos(pos).size(size).color(Color::rgb(shade, shade, shade));
            }
        }
        Draw.set_sampler(if viewer.image.size().x < 128 { Sampler::NEAREST } else { Sampler::LINEAR });
        Draw.quad().rect(rect).texture(&viewer.texture);
        // Where it goes.
        if hovered == Some(true) {
            Draw.quad().rect(area).color(rgba(0.3, 0.55, 1., 0.25));
        }
        drop(focused);
    }
}
