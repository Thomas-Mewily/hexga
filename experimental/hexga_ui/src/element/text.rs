use super::*;

/// What a [`UiText`] reads in its text, more than its chars: in [`UiTextAllowFlags`] (`UiTextAllow::Markdown | UiTextAllow::Url`).
/// [`UiTextAllow::NewLine`] by default.
#[bit_index(default = Self::NewLine)]
#[repr(u8)]
#[serde(rename_all = "snake_case")]
pub enum UiTextAllow {
    /// Markdown, read at every frame (see [`UiText::markdown`]): `# headings`, `**bold**`, `*italic*`, `` `code` ``, `~~strike~~`,
    /// `==highlight==`, lists (`-`, `1.`, `- [x]`), `> quotes`, ```` ``` ```` code blocks, `---` rules, `[links](url)`... Each line
    /// of the text is a line on the screen (nothing wraps), an empty line is a gap between two paragraphs.
    Markdown,
    /// `\n` goes to the next line. Without it, the text stays on one line: a `\n` is a space (and the markdown only has its
    /// inline syntax, and a heading).
    NewLine,
    /// The links can be clicked: `[text](url)` and `<https://...>` in markdown, and the urls written in the text (`https://...`).
    /// The clicked one is in the output ([`UiOutput::clicked_link`]). Without it, a link is drawn as text.
    Url,
}

/// A text, on one line or more (`\n`). Its size comes from its [`UiTextKind`] and the [`UiStyle`], its color from the
/// [`UiTheme`]. What it reads in its text: its [`UiTextAllowFlags`] (the `\n` only by default), ex: markdown, and links to click.
///
/// Aligned on the left of its space, or as [`UiDrawer::ui_align`] says (a button centers it).
///
/// ```ignore
/// ui.ui_add(UiText::title("Settings"));
/// // Formatted in the string of the frame, without allocating a `String`.
/// ui.ui_text(ui_format!("{score} points"));
/// // Markdown, with a link to click.
/// if let Some(url) = ui.ui_markdown("# Help\nRead **the** [book](https://example.com).").clicked_link() {
///     open(url);
/// }
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct UiText<T = String> {
    pub text: T,
    pub kind: UiTextKind,
    /// What it reads in its text.
    #[cfg_attr(feature = "serde", serde(default))]
    pub allow: UiTextAllowFlags,
}
impl<T> UiText<T> {
    /// A [`UiTextKind::Body`].
    pub const fn new(text: T) -> Self {
        Self { text, kind: UiTextKind::Body, allow: UiTextAllowFlags::DEFAULT }
    }
    /// A [`UiTextKind::Title`].
    pub const fn title(text: T) -> Self {
        Self { text, kind: UiTextKind::Title, allow: UiTextAllowFlags::DEFAULT }
    }
    /// A [`UiTextKind::Caption`].
    pub const fn caption(text: T) -> Self {
        Self { text, kind: UiTextKind::Caption, allow: UiTextAllowFlags::DEFAULT }
    }
    /// A [`UiTextKind::Body`] in markdown, on several lines, with links to click: [`UiTextAllow::Markdown`],
    /// [`UiTextAllow::NewLine`] and [`UiTextAllow::Url`].
    pub const fn markdown(text: T) -> Self {
        Self { text, kind: UiTextKind::Body, allow: UiTextAllowFlags::Markdown.union(UiTextAllowFlags::NewLine).union(UiTextAllowFlags::Url) }
    }
    pub fn with_kind(self, kind: UiTextKind) -> Self {
        Self { kind, ..self }
    }
    /// Reads `allow` in its text: `UiText::new("**Play**").with_allow(UiTextAllow::Markdown)`.
    pub fn with_allow(self, allow: impl Into<UiTextAllowFlags>) -> Self {
        Self { allow: allow.into(), ..self }
    }
}
impl<T> From<T> for UiText<T> {
    fn from(text: T) -> Self {
        Self::new(text)
    }
}
impl<D: UiDrawer, T: UiFormat> Drawable<D> for UiText<T> {
    /// The link clicked in it, if one was ([`UiTextAllow::Url`]).
    type Output = UiOutput<Option<String>>;
    fn draw_in(&self, ui: &mut D) -> Self::Output {
        let text = ui.with_ui(|ui| ui.text.write(&self.text));
        ui.with_ui_str(text, |ui, text| {
            // Plain, on several lines: drawn at once.
            let plain = self.allow == UiTextAllowFlags::DEFAULT;
            let size = match plain {
                true => ui.ui_text_size(text, self.kind),
                false => UiTextLayout::measure(ui, text, self.allow, self.kind),
            };
            // Measured: an empty text takes no space (only its margin).
            let alloc = ui.ui_alloc_exact(UiFloat::value_vec(size), Vector2::splat(true));
            let look = ui.ui_look(&alloc);
            let mut clicked = None;
            if alloc.is_visible() {
                let rect = alloc.align.unwrap_or(UiAlign::LEFT).place(alloc.rect, size);
                let y_up = ui.ui_current().y_up;
                // The top left corner of its first line.
                let pos = vec2(rect.pos.x, if y_up { rect.pos.y + rect.size.y } else { rect.pos.y });
                let mut clip = ui.ui_clip(alloc.clip);
                if plain {
                    let line = clip.ui_style().text.size(self.kind);
                    let line = clip.ui_world(&line);
                    clip.ui_paint(|theme, painter, style| theme.text(painter, style, &look, self.kind, text, pos, line));
                } else {
                    let paint = UiTextPaint { pos, y_up, look, id: alloc.id, clip: alloc.clip, width: size.x };
                    clicked = UiTextLayout::draw(&mut *clip, text, self.allow, self.kind, paint);
                }
            }
            UiOutput::new(clicked, alloc.id, alloc.rect)
        })
    }
}
impl<D: UiDrawer, T: UiFormat> UiElement<D> for UiText<T> {
    fn ui_size(&self, ui: &mut D) -> UiVec {
        let text = ui.with_ui(|ui| ui.text.write(&self.text));
        UiFloat::value_vec(ui.with_ui_str(text, |ui, text| match self.allow == UiTextAllowFlags::DEFAULT {
            true => ui.ui_text_size(text, self.kind),
            false => UiTextLayout::measure(ui, text, self.allow, self.kind),
        }))
    }
}
impl UiOutput<Option<String>> {
    /// The link clicked in a [`UiText`] (see [`UiTextAllow::Url`]).
    pub fn clicked_link(&self) -> Option<&str> {
        self.value.as_deref()
    }
}
