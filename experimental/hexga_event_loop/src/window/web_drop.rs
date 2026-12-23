//! The files dragged over the canvas and dropped on it, on the web: winit doesn't see them. The browser gives the content of a
//! dropped file, not its path: it is copied into `Fs` (see [`DroppedFile::path`]).
use crate::app::{AppEventAction, AppEventCustom, AppProxy, AppSendEvent, AsyncEvent, DroppedFile, FileEvent};
use hexga_async::AsyncSpawn;
use hexga_core::prelude::*;
use hexga_io::prelude::*;
use std::path::Path;
use wasm_bindgen::{JsCast, closure::Closure};
use web_sys::{DragEvent, EventTarget, File};
use winit::platform::web::WindowExtWebSys;

/// Sends the [`FileEvent`]s of the canvas of `window`, for as long as the page lives.
pub(crate) fn listen<Ev: AsyncEvent>(window: &winit::window::Window, proxy: &AppProxy<Ev>) {
    let Some(canvas) = window.canvas() else {
        return;
    };
    let send = |proxy: &AppProxy<Ev>, event: FileEvent| {
        let _ = proxy.send_event(AppEventCustom::Event(AppEventAction::File(event)));
    };

    let hover = proxy.clone();
    on(&canvas, "dragenter", move |event| {
        event.prevent_default();
        let Some(items) = event.data_transfer().map(|transfer| transfer.items()) else {
            return;
        };
        // Only their type: the browser gives the rest on the drop.
        for item in (0..items.length()).filter_map(|i| items.get(i)).filter(|item| item.kind() == "file") {
            send(&hover, FileEvent::Hover(DroppedFile { mime: item.type_(), ..Default::default() }));
        }
    });
    on(&canvas, "dragover", |event| {
        // Else the browser opens the file in place of the page.
        event.prevent_default();
        if let Some(transfer) = event.data_transfer() {
            transfer.set_drop_effect("copy");
        }
    });
    let cancel = proxy.clone();
    on(&canvas, "dragleave", move |_| send(&cancel, FileEvent::HoveredCancel));
    let drop = proxy.clone();
    on(&canvas, "drop", move |event| {
        event.prevent_default();
        let Some(files) = event.data_transfer().and_then(|transfer| transfer.files()) else {
            return;
        };
        for file in (0..files.length()).filter_map(|i| files.get(i)) {
            let proxy = drop.clone();
            async move {
                match copy(&file).await {
                    Some(dropped) => send(&proxy, FileEvent::Drop(dropped)),
                    None => warn!("can't read the dropped file {}", file.name()),
                }
            }
            .spawn();
        }
    });
}

/// Calls `f` on each event `name` of `target`, for as long as the page lives.
fn on(target: &EventTarget, name: &str, f: impl FnMut(DragEvent) + 'static) {
    let listener = Closure::<dyn FnMut(DragEvent)>::new(f);
    let _ = target.add_event_listener_with_callback(name, listener.as_ref().unchecked_ref());
    listener.forget();
}

/// Copies the content of the dropped file into `Fs`, in [`DroppedFile::WEB_DIR_NAME`].
async fn copy(file: &File) -> Option<DroppedFile> {
    let content = wasm_bindgen_futures::JsFuture::from(file.array_buffer()).await.ok()?;
    let bytes = js_sys::Uint8Array::new(&content).to_vec();
    let name = file.name();
    let path = Path::new(DroppedFile::WEB_DIR_NAME).join(&name);
    if !Fs.exist_at(DroppedFile::WEB_DIR_NAME) {
        Fs.create_dir(DroppedFile::WEB_DIR_NAME).ok()?;
    }
    Fs.write_bytes_at(&path, bytes).ok()?;
    Some(DroppedFile { path, name, mime: file.type_() })
}
