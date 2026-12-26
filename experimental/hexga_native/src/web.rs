//! The web: the files are in [`Fs`] (in memory), the browser opens them in a tab and downloads them.
use super::*;
use wasm_bindgen::{JsCast, JsValue, closure::Closure};
use web_sys::{Blob, BlobPropertyBag, HtmlAnchorElement, Url};

/// How long a file given to the browser (a tab, a download) is kept: enough for it to read it.
const BLOB_LIFETIME_MS: i32 = 60_000;

fn error(error: JsValue) -> IoError {
    IoError::other(format!("{error:?}"))
}

fn window() -> IoResult<web_sys::Window> {
    web_sys::window().ok_or_else(|| IoError::new(IoErrorKind::Unsupported, "No window"))
}

/// The type of the file, for the browser to show it (see [`PathMimeType`]): what it doesn't know is downloaded. The text is read
/// in utf-8.
fn mime(path: &Path) -> &'static str {
    match path.mime_type() {
        "text/plain" => "text/plain;charset=utf-8",
        "text/html" => "text/html;charset=utf-8",
        mime => mime,
    }
}

/// The bytes as a file for the browser (a `blob:` url), removed after [`BLOB_LIFETIME_MS`].
fn blob_url(bytes: &[u8], mime: &str) -> IoResult<String> {
    let parts = js_sys::Array::of1(&js_sys::Uint8Array::from(bytes));
    let options = BlobPropertyBag::new();
    options.set_type(mime);
    let blob = Blob::new_with_u8_array_sequence_and_options(&parts, &options).map_err(error)?;
    let url = Url::create_object_url_with_blob(&blob).map_err(error)?;
    let revoked = url.clone();
    let revoke = Closure::once_into_js(move || {
        let _ = Url::revoke_object_url(&revoked);
    });
    window()?.set_timeout_with_callback_and_timeout_and_arguments_0(revoke.unchecked_ref(), BLOB_LIFETIME_MS).map_err(error)?;
    Ok(url)
}

fn open_tab(url: &str) -> IoResult {
    match window()?.open_with_url_and_target(url, "_blank").map_err(error)? {
        Some(_) => Ok(()),
        None => Err(IoError::new(IoErrorKind::PermissionDenied, "The browser blocked the new tab")),
    }
}

pub(crate) fn open(path: &Path) -> IoResult {
    let path = Fs.resolve_path(path)?;
    let bytes = Fs.read_bytes_at(&path)?;
    open_tab(&blob_url(&bytes, mime(&path))?)
}

pub(crate) fn open_url(url: &str) -> IoResult {
    open_tab(url)
}

pub(crate) fn reveal(path: &Path) -> IoResult {
    Err(IoError::new_with_path(IoErrorKind::Unsupported, "No file explorer on the web", path))
}

pub(crate) fn download_dir() -> Option<PathBuf> {
    None
}

/// The first language of the browser. A program in a terminal on the web (WASI) has no window to ask.
pub(crate) fn locale() -> Option<String> {
    if cfg!(target_os = "wasi") {
        return None;
    }
    web_sys::window()?.navigator().language()
}

/// The browser only gives it later (a promise), once the user allows it.
pub(crate) fn get_clipboard() -> Option<String> {
    None
}

pub(crate) fn set_clipboard(_text: String) -> IoResult {
    Err(IoError::new(IoErrorKind::Unsupported, "No clipboard on the web"))
}

/// The browser chooses where it goes: only the name.
pub(crate) fn download(name: &Path) -> IoResult<PathBuf> {
    Ok(name.to_path_buf())
}

/// The browser downloads it.
pub(crate) fn write(path: &Path, bytes: Cow<'static, [u8]>) -> IoResult {
    let url = blob_url(&bytes, mime(path))?;
    let document = window()?.document().ok_or_else(|| IoError::new(IoErrorKind::Unsupported, "No document"))?;
    let link: HtmlAnchorElement = document.create_element("a").map_err(error)?.dyn_into().map_err(|_| IoError::other("Not a link"))?;
    link.set_href(&url);
    link.set_download(&path.file_name().map(|name| name.to_string_lossy()).unwrap_or_default());
    link.click();
    Ok(())
}

/// The browser gives the content, not the path: copied into [`Fs`], in [`PICKED_DIR_NAME`].
#[cfg(feature = "dialog")]
pub(crate) async fn picked(file: rfd::FileHandle) -> Option<PathBuf> {
    let path = Path::new(PICKED_DIR_NAME).join(file.file_name());
    let bytes = file.read().await;
    if !Fs.exist_at(PICKED_DIR_NAME) {
        Fs.create_dir(PICKED_DIR_NAME).ok()?;
    }
    Fs.write_bytes_at(&path, bytes).ok()?;
    Some(path)
}
