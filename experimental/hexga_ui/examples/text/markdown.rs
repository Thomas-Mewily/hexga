//! Texts in markdown, read at every frame: headings, bold, italic, codes, quotes, lists, code blocks, and links to click.
//!
//! - Uncheck "Markdown", "New line" or "Url": the texts on the left are drawn without it (`UiText::with_allow`).
//! - Click the button, or the link under it: they open the same url in the web browser (`Native.open_url`).
//! - Hover a link: its color follows the cursor.
//!
//! Run with `cargo run -p hexga_ui --example markdown`
use hexga_engine::prelude::*;

const URL: &str = "https://www.youtube.com/watch?v=dQw4w9WgXcQ";

const INLINE: &str = r"# Markdown in a UiText
Read at **every frame**: a *short* text in general.

## Inline
**bold**, __bold__, *italic*, _italic_, ***both***
~~strike~~, ==highlight==, `code` and \*escaped\*
A [link](https://thomas-mewily.github.io/hexga/), and an url:
https://thomas-mewily.github.io/hexga/

Heading underlined
------------------
A line, then a rule:
***";

const BLOCKS: &str = r"## Blocks
> A quote, with **bold** in it
> > and a quote in a quote

- A list
  - in a list
- [x] A task done
- [ ] A task to do

1. First
2. Second

```
fn main() {
    println!(*not italic*);
}
```";

#[hexga_engine::main]
async fn main() {
    CurrentWindow.set_title("hexga_ui: markdown".to_string());
    let (mut markdown, mut new_line, mut url) = (true, true, true);
    let mut status = String::from("Nothing opened yet.");

    loop {
        AppLoop.next_frame().await;
        let _focus = Draw.focus(Rect2::ASPECT_16_9);
        let ui = &mut Draw;
        Draw.quad().rect(ui.ui_root()).color(Color::rgba(0.004, 0.005, 0.008, 1.));
        let allow = UiTextAllowFlags::EMPTY.with(UiTextAllow::Markdown, markdown).with(UiTextAllow::NewLine, new_line).with(UiTextAllow::Url, url);
        let mut opened = None;

        let mut columns = ui.ui_container(UiVec::ZERO, UiSeparatorAxis::X);
        {
            let mut left = columns.ui_panel(UiVec::new(UiFloat::monitor_min(0.8), UiFloat::ZERO), UiSeparatorAxis::Y);
            {
                let mut row = left.ui_container(UiVec::new(UiFloat::ZERO, UiFloat::monitor_min(0.045)), UiSeparatorAxis::X);
                row.ui_checkbox(&mut markdown, "Markdown");
                row.ui_checkbox(&mut new_line, "New line");
                row.ui_checkbox(&mut url, "Url");
            }
            left.ui_separator();
            // Side by side, with the same flags.
            let mut texts = left.ui_container(UiVec::ZERO, UiSeparatorAxis::X);
            for text in [INLINE, BLOCKS] {
                let mut column = texts.ui_container(UiVec::new(UiFloat::monitor_min(0.4), UiFloat::ZERO), UiSeparatorAxis::Y);
                opened = opened.or(column.ui_add(UiText::new(text).with_allow(allow)).value);
            }
        }
        {
            let mut right = columns.ui_panel(UiVec::ZERO, UiSeparatorAxis::Y);
            right.ui_markdown("## Open an url");
            // A button with a text in markdown.
            if right.ui_add(UiButton::new(UiText::markdown("**Click me** to open an *url*"))).is_clicked() {
                opened = Some(URL.to_owned());
            }
            // A link in markdown: the text gives it when it is clicked.
            opened = opened.or(right.ui_markdown(ui_format!("Or click [this **link**]({URL}).")).value);
            right.ui_separator();
            right.ui_add(UiText::caption(status.as_str()));
        }
        drop(columns);

        if let Some(url) = opened {
            status = match Native.open_url(&url) {
                Ok(()) => format!("Opened {url}"),
                Err(error) => format!("Can't open {url}: {error}"),
            };
        }
    }
}
