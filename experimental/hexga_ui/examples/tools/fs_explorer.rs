//! A reusable file explorer backed by Hexga's filesystem traits (in-memory, scoped, sandboxed or the disk).
//! Open a file, edit its text and save it. New files and folders are created only when their buttons are clicked.
//! This demo uses FsMemory on desktop and web, so edits stay in the demo.
//! Run with `cargo run -p hexga_ui --example fs_explorer`.
use hexga_engine::prelude::*;
use hexga_io::FsMemory;

#[hexga_engine::main]
async fn main() {
    let files = FsMemory::default();
    files.write_bytes_at("/demo/readme.txt", b"This explorer uses FileSystemRead and FileSystemWrite.\n\nEdit this text and press Save.\nYour changes stay in this in-memory filesystem.".as_slice()).unwrap();
    files.write_bytes_at("/demo/notes/todo.txt", b"Browse folders\nCreate a file\nEdit and save it".as_slice()).unwrap();
    let mut explorer = UiFileExplorer::new("/demo");
    explorer.open(&files, "/demo/readme.txt").unwrap();
    Draw.ui_style_mut(|s| {
        s.text.body = UiFloat::viewport_min(0.025);
        s.text.title = UiFloat::viewport_min(0.035);
        s.field.size.y = UiFloat::viewport_min(0.045);
        s.button.size.y = UiFloat::viewport_min(0.045);
        s.margin = UiVec::splat(UiFloat::viewport_min(0.003));
        s.padding = UiFloat::viewport_min(0.006);
    });
    loop {
        AppLoop.next_frame().await;
        let _focus = Draw.focus(Rect2::ASPECT_16_9);
        Draw.quad().rect(Draw.ui_root()).color(Color::rgb(0.015, 0.02, 0.03));
        explorer.show_writable(&mut Draw, &files, UiVec::ZERO);
    }
}
