🚧 **Warning: Experimental Crate!** 🚧

This crate is currently in **beta** and **experimental**.
It is subject to **breaking changes** in future releases.
Use it at your own risk, and keep in mind that the API may change in future versions.


# hexga_native

What the platform does for the app outside of its window, with [`Native`]. Also on the web.

- [`Native::open`]: opens a file with the app the platform uses for it (an image in the image viewer...), a directory in the
  file explorer. On the web: in a new tab of the browser, from the files of `Fs` (in memory).
- [`Native::open_url`]: opens a link in the web browser (a new tab on the web).
- [`Native::reveal`]: shows a file in the file explorer, selected.
- [`Native::download`]: saves a file in the download folder, without asking. On the web: the browser downloads it.
- [`Native::get_clipboard`] and [`Native::set_clipboard`]: the text of the clipboard, [`Native::get_clipboard_image`] and
  [`Native::set_clipboard_image`]: its image. On the web, they can only be copied, not read.
- [`Native::open_file`], [`Native::open_files`], [`Native::open_dir`] and [`Native::save_file`]: the open and save as dialogs of
  the platform, described by a [`FileDialog`]. They don't stop the app: their [`DialogAnswer`] comes later, asked each frame
  with [`DialogAnswer::take`], or awaited.

The picked files are paths that `Fs` reads: on the web, they are copied into it (in [`PICKED_DIR_NAME`]). A [`SaveTarget`]
(from a save dialog, or a download) writes the bytes, or encodes a value with the extension of its file
([`SaveTarget::save`]): on the web, the browser downloads it.

```rust ignore
use hexga_native::prelude::*;

Native.open_url("https://github.com/Thomas-Mewily/hexga")?;
Native.download("scores.txt")?.write(b"1. you: 9000".to_vec())?;

// Asked once, then each frame until it answers:
let mut open = Native.open_file(FileDialog::new().with_filter("Image", ["png", "jpg"]));
if let Some(path) = open.take() {
    let image = Image::load(path)?;
}
```

The engine (`hexga_engine`) opens the dialogs over its window, and draws a new frame when one answers.

## Main Hexga crate

Check `hexga` : <https://crates.io/crates/hexga> if you are interested in a quick start, it regroup multiple hexga crates.
