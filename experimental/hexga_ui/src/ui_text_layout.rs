//! The layout of a [`UiText`] that reads more than its chars ([`UiTextAllowFlags`]): markdown, links to click... Read at every
//! frame, without allocating: the text is drawn piece by piece ([`UiTextSpan`]), each with its format.
use super::*;

/// The format of a piece of a text ([`UiTextSpan`]), in [`UiTextFormatFlags`].
#[bit_index]
#[repr(u8)]
#[serde(rename_all = "snake_case")]
pub enum UiTextFormat {
    /// `**bold**` or `__bold__`, and the headings.
    Bold,
    /// `*italic*` or `_italic_`.
    Italic,
    /// `~~strike~~`.
    Strike,
    /// `==highlight==`.
    Highlight,
    /// `` `code` ``, in a line: on its own background.
    Code,
    /// A line of a code block: on the background of the block ([`UiTextBlock::Code`]).
    CodeBlock,
    /// A link: `[text](url)`, `<https://...>`, or `https://...` (see [`UiTextAllow::Url`]).
    Link,
    /// In a `> quote`.
    Quote,
}

/// A piece of a text with one format, drawn by [`UiTheme::text_span`]: the whole text without markdown, a word in bold...
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UiTextSpan<'a> {
    pub text: &'a str,
    /// The top left corner of its text.
    pub pos: Vec2,
    /// The height of its text (see [`DrawerText`]).
    pub size: float,
    /// Its space on its line, all the height of the line: the background of a code.
    pub rect: Rect2,
    pub format: UiTextFormatFlags,
    /// `1` to `6` in a heading (`#` to `######`), else `0`.
    pub heading: u8,
    /// In a link: its state (hot, held down...). The whole link reads the input at once.
    pub link: Option<UiLook>,
    /// If the `y` of the world goes up: the top of the text is then its largest `y`.
    pub y_up: bool,
}
impl UiTextSpan<'_> {
    /// How much wider a bold text is, times its size: it is drawn twice, offset by it.
    pub const BOLD: float = 0.04;
}

/// What goes around the texts in markdown, drawn by [`UiTheme::text_block`] in its rectangle.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum UiTextBlock {
    /// The background of a code block (between two ```` ``` ````, or indented by 4 spaces).
    Code,
    /// The bar on the left of a `> quote`, one by level.
    Quote,
    /// A line across the text: `---`.
    Rule,
    /// The bullet of an item of a list (`-`, `*`, `+`): `level` `0` in the first list, `1` in a sub list...
    Bullet { level: usize },
    /// The box of a task: `- [ ]`, `- [x]`.
    Task { checked: bool },
}

/// The height of a heading `#` to `######`, times the one of the text.
const HEADING: [float; 6] = [1.8, 1.5, 1.25, 1.1, 1.0, 0.9];
/// Times the height of a line of the text: between two paragraphs, and before a heading.
const GAP: float = 0.45;
const HEADING_GAP: float = 0.25;
/// Times the size of the text: the indentation of a level of quote, and of list.
const QUOTE: float = 1.0;
const LIST: float = 1.2;
/// Times the size of the text: around a code in a line, and around a code block.
const CODE_PAD: float = 0.2;
const BLOCK_PAD: float = 0.45;

/// Where and how a [`UiText`] is drawn by [`UiTextLayout::draw`].
#[derive(Clone, Copy, Debug)]
pub(crate) struct UiTextPaint {
    /// The top left corner of the text.
    pub pos: Vec2,
    pub y_up: bool,
    pub look: UiLook,
    /// The id of the text: the ids of its links are made from it.
    pub id: UiID,
    /// Where it can be seen, in pixels.
    pub clip: Rect2i,
    /// The width of the text, measured: a rule goes across it.
    pub width: float,
}

/// Lays a text out, line by line and piece by piece: to measure it, or to draw it. The positions are from its top left corner,
/// `y` going down.
pub(crate) struct UiTextLayout<'a, D> {
    ui: &'a mut D,
    allow: UiTextAllowFlags,
    kind: UiTextKind,
    paint: Option<UiTextPaint>,
    /// `false` while measuring a part, before drawing it.
    drawing: bool,
    /// The height of the text, and of its lines, without markdown.
    base: float,
    base_line: float,
    /// From the top of the text to the top of the current line.
    top: float,
    /// The pen, on the current line.
    x: float,
    /// The height of the text of the current line, and of the line.
    size: float,
    line: float,
    /// Added to every piece: in a quote.
    format: UiTextFormatFlags,
    heading: u8,
    /// The widest line.
    width: float,
    /// The links so far: the index of the next one, for its id.
    links: u64,
    /// The state of the link being drawn.
    link: Option<UiLook>,
    clicked: Option<String>,
}
impl<'a, D: UiDrawer> UiTextLayout<'a, D> {
    fn new(ui: &'a mut D, allow: UiTextAllowFlags, kind: UiTextKind, paint: Option<UiTextPaint>) -> Self {
        let base = ui.ui_style().text.size(kind);
        let base = ui.ui_world(&base);
        let base_line = ui.text_size("A", base).y;
        Self {
            ui,
            allow,
            kind,
            paint,
            drawing: paint.is_some(),
            base,
            base_line,
            top: 0.,
            x: 0.,
            size: base,
            line: base_line,
            format: UiTextFormatFlags::EMPTY,
            heading: 0,
            width: 0.,
            links: 0,
            link: None,
            clicked: None,
        }
    }
    /// The size of `text` in the world, as drawn by [`Self::draw`].
    pub(crate) fn measure(ui: &'a mut D, text: &str, allow: UiTextAllowFlags, kind: UiTextKind) -> Vec2 {
        let mut layout = Self::new(ui, allow, kind, None);
        layout.text(text);
        vec2(layout.width, layout.top)
    }
    /// Draws `text`, in the scissor of the text. Gives the link clicked in it.
    pub(crate) fn draw(ui: &'a mut D, text: &str, allow: UiTextAllowFlags, kind: UiTextKind, paint: UiTextPaint) -> Option<String> {
        let mut layout = Self::new(ui, allow, kind, Some(paint));
        layout.text(text);
        layout.clicked
    }

    fn text(&mut self, text: &str) {
        match (self.allow.is_markdown(), self.allow.is_new_line()) {
            (true, true) => self.markdown(text),
            // A heading, or an inline syntax.
            (true, false) if !is_blank(text) => {
                self.content_line(text, 0., None, &mut None);
            }
            (true, false) => {}
            (false, true) if !text.is_empty() => {
                for line in text.split('\n') {
                    self.begin_line(self.base, 0.);
                    self.inline(line.strip_suffix('\r').unwrap_or(line));
                    self.end_line();
                }
            }
            (false, false) if !text.is_empty() => {
                self.begin_line(self.base, 0.);
                self.inline(text);
                self.end_line();
            }
            (false, _) => {}
        }
    }

    fn markdown(&mut self, text: &str) {
        let mut lines = text.split('\n').map(|line| line.strip_suffix('\r').unwrap_or(line)).peekable();
        let (mut gap, mut list) = (false, None);
        while let Some(line) = lines.next() {
            if is_blank(line) {
                gap = true;
                continue;
            }
            let after_gap = std::mem::take(&mut gap) || self.top == 0.;
            if after_gap && self.top > 0. {
                self.top += self.base_line * GAP;
            }
            if let Some((fence, len)) = fence(line) {
                list = None;
                let count = lines.clone().take_while(|line| !closes_fence(line, fence, len)).count();
                self.code_block(lines.clone().take(count), 0.);
                // Its lines, and the fence that closes it.
                lines.nth(count);
                continue;
            }
            if after_gap && list.is_none() && is_indented_code(line) {
                let count = lines.clone().take_while(|line| is_indented_code(line)).count();
                self.code_block(std::iter::once(line).chain(lines.clone().take(count)).map(code_indent), 0.);
                for _ in 0..count {
                    lines.next();
                }
                continue;
            }
            let (depth, rest) = quote(line);
            let top = self.top;
            if depth > 0 {
                self.format = UiTextFormat::Quote.into();
            }
            if depth > 0 && is_blank(rest) {
                self.top += self.base_line * GAP;
            } else {
                // Underlined, out of a quote.
                let next = if depth == 0 { lines.peek().copied() } else { None };
                if self.content_line(rest, depth as float * self.base * QUOTE, next, &mut list) {
                    lines.next();
                }
            }
            for level in 0..depth {
                let x = (level as float * QUOTE + 0.2) * self.base;
                self.block(UiTextBlock::Quote, x, top, self.base * 0.12, self.top - top);
            }
            self.format = UiTextFormatFlags::EMPTY;
        }
    }

    /// A line out of a code block, `left` from the left of the text: a rule, a heading, an item of a list, or a paragraph. `next`:
    /// the line after it, that can underline it (`===`, `---`). Gives `true` if it took `next`.
    fn content_line(&mut self, line: &str, left: float, next: Option<&str>, list: &mut Option<ListState>) -> bool {
        if is_rule(line) {
            *list = None;
            self.rule(left);
            return false;
        }
        if let Some((level, content)) = heading(line) {
            *list = None;
            self.heading_line(level, content, left);
            return false;
        }
        if let Some((indent, number, content)) = list_item(line) {
            let mut items = list.unwrap_or_default();
            let level = items.level(indent);
            items.text = self.list_item(level, number, content, left);
            *list = Some(items);
            return false;
        }
        let (indent, content) = indent(line);
        if let Some(level) = next.and_then(setext) {
            *list = None;
            self.heading_line(level, content.trim_end(), left);
            return true;
        }
        // In the last item of a list.
        let left = match *list {
            Some(items) if indent >= 2 => items.text,
            _ => {
                *list = None;
                left
            }
        };
        // A `\` at the end is a line break: they all are.
        let content = content.trim_end();
        self.begin_line(self.base, left);
        self.inline(content.strip_suffix('\\').unwrap_or(content));
        self.end_line();
        false
    }

    fn heading_line(&mut self, level: u8, content: &str, left: float) {
        if self.top > 0. {
            self.top += self.base_line * HEADING_GAP;
        }
        self.begin_line(self.base * HEADING[level as usize - 1], left);
        self.heading = level;
        let allow = self.allow;
        parse_inline(content, UiTextFormat::Bold.into(), allow, self);
        self.heading = 0;
        self.end_line();
    }

    /// An item of a list at `level`: its bullet or its number, its box if it is a task, and its text. Gives where its text starts.
    fn list_item(&mut self, level: usize, number: Option<&str>, content: &str, left: float) -> float {
        let base = self.base;
        let start = left + level as float * base * LIST;
        self.begin_line(base, start);
        match number {
            Some(number) => {
                self.span(number, UiTextFormatFlags::EMPTY);
                self.x = (self.x + base * 0.35).max(start + base);
            }
            None => {
                let side = self.line * 0.3;
                self.block(UiTextBlock::Bullet { level }, start + base * 0.3, self.top + self.line * 0.45 - side / 2., side, side);
                self.x = start + base;
            }
        }
        let content = match task(content) {
            Some((checked, rest)) => {
                let side = self.line * 0.62;
                self.block(UiTextBlock::Task { checked }, self.x, self.top + self.line * 0.45 - side / 2., side, side);
                self.x += side + base * 0.35;
                rest
            }
            None => content,
        };
        let text = self.x;
        self.inline(content);
        self.end_line();
        text
    }

    fn rule(&mut self, left: float) {
        self.begin_line(self.base, left);
        let thickness = self.base * 0.08;
        // The width of the text when it is drawn (measured with this one).
        let right = self.paint.map_or(left + self.base * 3., |paint| paint.width);
        self.block(UiTextBlock::Rule, left, self.top + (self.line - thickness) / 2., (right - left).max(0.), thickness);
        self.end_line();
    }

    /// A code block: its lines as they are, on a background.
    fn code_block<'t, I: Iterator<Item = &'t str> + Clone>(&mut self, lines: I, left: float) {
        let pad = self.base * BLOCK_PAD;
        let (mut count, mut widest) = (0, 0.);
        for line in lines.clone() {
            self.begin_line(self.base, left + pad);
            count += 1;
            widest = float::max(widest, self.span_width(line, UiTextFormat::CodeBlock.into()));
        }
        // Behind its lines.
        self.block(UiTextBlock::Code, left, self.top, widest + pad * 2., count as float * self.base_line + pad * 2.);
        self.top += pad;
        for line in lines {
            self.begin_line(self.base, left + pad);
            self.span(line, UiTextFormat::CodeBlock.into());
            self.end_line();
        }
        self.top += pad;
    }

    /// Starts a line of text `size` high, `left` from the left of the text.
    fn begin_line(&mut self, size: float, left: float) {
        self.size = size;
        self.line = if size == self.base { self.base_line } else { self.ui.text_size("A", size).y };
        self.x = left;
    }
    fn end_line(&mut self) {
        self.top += self.line;
    }

    /// The inline syntax of a line.
    fn inline(&mut self, text: &str) {
        let allow = self.allow;
        parse_inline(text, UiTextFormatFlags::EMPTY, allow, self);
    }

    /// A rectangle of the text (from its top left corner, `y` going down), in the world.
    fn world(&self, x: float, top: float, width: float, height: float) -> Rect2 {
        let (pos, y_up) = self.paint.map_or((Vec2::ZERO, false), |paint| (paint.pos, paint.y_up));
        Rect2::new(vec2(pos.x + x, if y_up { pos.y - top - height } else { pos.y + top }), vec2(width, height))
    }

    /// A piece of text on the current line, without `\n` nor `\t`.
    fn piece(&mut self, text: &str, format: UiTextFormatFlags) {
        if text.is_empty() {
            return;
        }
        let (format, size) = (format | self.format, self.size);
        let pad = if format.is_code() { size * CODE_PAD } else { 0. };
        let bold = if format.is_bold() { size * UiTextSpan::BOLD } else { 0. };
        let width = self.ui.text_size(text, size).x + bold + pad * 2.;
        if let Some(paint) = self.paint.filter(|_| self.drawing) {
            let span = UiTextSpan {
                text,
                pos: self.world(self.x + pad, self.top, 0., 0.).pos,
                size,
                rect: self.world(self.x, self.top, width, self.line),
                format,
                heading: self.heading,
                link: self.link,
                y_up: paint.y_up,
            };
            let kind = self.kind;
            self.ui.ui_paint(|theme, painter, style| theme.text_span(painter, style, &paint.look, kind, &span));
        }
        self.x += width;
        self.width = self.width.max(self.x);
    }

    /// The width of `text` drawn by [`InlineSink::span`], without drawing it.
    fn span_width(&mut self, text: &str, format: UiTextFormatFlags) -> float {
        let (x, drawing) = (self.x, self.drawing);
        self.drawing = false;
        self.span(text, format);
        let width = self.x - x;
        (self.x, self.drawing) = (x, drawing);
        width
    }

    /// The content of a link: in markdown, or as it is (`raw`).
    fn link_content(&mut self, content: &str, raw: bool, format: UiTextFormatFlags) {
        match raw {
            true => self.span(content, format),
            false => {
                let allow = self.allow;
                parse_inline(content, format, allow, self);
            }
        }
    }

    /// Draws a block, `y` going down from the top of the text.
    fn block(&mut self, block: UiTextBlock, x: float, top: float, width: float, height: float) {
        self.width = self.width.max(x + width);
        if let Some(paint) = self.paint.filter(|_| self.drawing) {
            let rect = self.world(x, top, width, height);
            self.ui.ui_paint(|theme, painter, style| theme.text_block(painter, style, &paint.look, block, rect));
        }
    }
}
impl<D: UiDrawer> InlineSink for UiTextLayout<'_, D> {
    fn span(&mut self, text: &str, format: UiTextFormatFlags) {
        // On one line: a `\n` is a space. A `\t` is 4.
        let mut rest = text;
        while let Some(i) = rest.find(['\n', '\t']) {
            self.piece(&rest[..i], format);
            let spaces = if rest.as_bytes()[i] == b'\t' { "    " } else { " " };
            self.x += self.ui.text_size(spaces, self.size).x;
            rest = &rest[i + 1..];
        }
        self.piece(rest, format);
    }
    fn link(&mut self, content: &str, url: &str, raw: bool, format: UiTextFormatFlags) {
        let format = format | UiTextFormat::Link;
        let index = self.links;
        self.links += 1;
        let Some(paint) = self.paint.filter(|_| self.drawing) else {
            return self.link_content(content, raw, format);
        };
        // Measured, to read the input at once over all of it, then drawn with its state.
        let start = self.x;
        self.drawing = false;
        self.link_content(content, raw, format);
        self.drawing = true;
        let rect = self.world(start, self.top, self.x - start, self.line);
        self.x = start;
        let alloc = UiAlloc { id: paint.id.child_hint(index), outer: rect, rect, clip: self.ui.ui_clip_of(rect, paint.clip), align: None };
        let interaction = self.ui.ui_interact(&alloc, UiSense::CLICK);
        self.ui.ui_cursor_over(&interaction, UiCursor::Pointer);
        if interaction.clicked {
            self.clicked = Some(url.to_owned());
        }
        self.link = Some(interaction.look);
        self.link_content(content, raw, format);
        self.link = None;
    }
}

/// The levels of the list the last lines are in, from the indentation of its items.
#[derive(Clone, Copy, Debug, Default)]
struct ListState {
    indents: [usize; 8],
    len: usize,
    /// Where the text of its last item starts: the lines indented after it go there.
    text: float,
}
impl ListState {
    /// The level of an item indented by `indent`: more than the previous one, it is in a sub list.
    fn level(&mut self, indent: usize) -> usize {
        while self.len > 0 && self.indents[self.len - 1] > indent {
            self.len -= 1;
        }
        if (self.len == 0 || self.indents[self.len - 1] < indent) && self.len < self.indents.len() {
            self.indents[self.len] = indent;
            self.len += 1;
        }
        self.len - 1
    }
}

/// What reads the pieces of a line: the layout (or a test).
trait InlineSink {
    /// A piece of text, drawn as it is.
    fn span(&mut self, text: &str, format: UiTextFormatFlags);
    /// A link to `url`: `content` is in markdown, or as it is (`raw`). Only with [`UiTextAllow::Url`].
    fn link(&mut self, content: &str, url: &str, raw: bool, format: UiTextFormatFlags);
}

fn emit<S: InlineSink>(sink: &mut S, text: &str, format: UiTextFormatFlags) {
    if !text.is_empty() {
        sink.span(text, format);
    }
}

/// Reads the inline markdown of a line, `format` added to its pieces (only its urls without [`UiTextAllow::Markdown`]): gives
/// them to `sink`. All its indexes are on ascii chars: on chars of the text.
fn parse_inline<S: InlineSink>(text: &str, format: UiTextFormatFlags, allow: UiTextAllowFlags, sink: &mut S) {
    // Not a link in a link.
    let (markdown, url) = (allow.is_markdown(), allow.is_url() && !format.is_link());
    let bytes = text.as_bytes();
    let (mut i, mut start) = (0, 0);
    while i < bytes.len() {
        let b = bytes[i];
        if markdown {
            // The escaped char starts the next piece.
            if b == b'\\' && bytes.get(i + 1).is_some_and(u8::is_ascii_punctuation) {
                emit(sink, &text[start..i], format);
                start = i + 1;
                i += 2;
                continue;
            }
            if b == b'`' {
                let n = run(bytes, i, b'`');
                match code_close(bytes, i + n, n) {
                    Some(close) => {
                        emit(sink, &text[start..i], format);
                        sink.span(code_trim(&text[i + n..close]), format | UiTextFormat::Code);
                        i = close + n;
                        start = i;
                    }
                    None => i += n,
                }
                continue;
            }
            if matches!(b, b'*' | b'_' | b'~' | b'=') {
                let n = run(bytes, i, b);
                if let Some((add, len)) = emphasis(b, n)
                    && can_open(text, i, n, b)
                    && let Some(close) = emphasis_close(bytes, i + len, b, len)
                {
                    emit(sink, &text[start..i], format);
                    parse_inline(&text[i + len..close], format | add, allow, sink);
                    i = close + len;
                    start = i;
                } else {
                    i += n;
                }
                continue;
            }
            let image = b == b'!' && bytes.get(i + 1) == Some(&b'[');
            if (b == b'[' && !format.is_link()) || image {
                if let Some((content, dest, end)) = link_at(text, i + image as usize) {
                    emit(sink, &text[start..i], format);
                    match (image, url) {
                        // Its description.
                        (true, _) => emit(sink, content, format),
                        (false, true) => sink.link(content, dest, false, format),
                        (false, false) => parse_inline(content, format, allow, sink),
                    }
                    i = end;
                    start = i;
                    continue;
                }
            }
            if b == b'<' && let Some(close) = text[i + 1..].find('>') {
                let content = &text[i + 1..i + 1 + close];
                if !content.contains(char::is_whitespace) && (content.contains("://") || content.starts_with("mailto:")) {
                    emit(sink, &text[start..i], format);
                    match url {
                        true => sink.link(content, content, true, format),
                        false => sink.span(content, format),
                    }
                    i += close + 2;
                    start = i;
                    continue;
                }
            }
        }
        if url && b == b'h' && (i == 0 || !bytes[i - 1].is_ascii_alphanumeric()) && let Some(end) = bare_url(text, i) {
            emit(sink, &text[start..i], format);
            sink.link(&text[i..end], &text[i..end], true, format);
            i = end;
            start = i;
            continue;
        }
        i += 1;
    }
    emit(sink, &text[start..], format);
}

/// How many `c` follow each other from `i`.
fn run(bytes: &[u8], i: usize, c: u8) -> usize {
    bytes[Ord::min(i, bytes.len())..].iter().take_while(|&&b| b == c).count()
}

/// The start of the `n` backticks that close a code, from `from`.
fn code_close(bytes: &[u8], from: usize, n: usize) -> Option<usize> {
    let mut j = from;
    while j < bytes.len() {
        if bytes[j] != b'`' {
            j += 1;
            continue;
        }
        let m = run(bytes, j, b'`');
        if m == n {
            return Some(j);
        }
        j += m;
    }
    None
}

/// A code without the space on each side, if it has both: `` ` `a` ` `` is `` `a` ``.
fn code_trim(code: &str) -> &str {
    match code.len() >= 2 && code.starts_with(' ') && code.ends_with(' ') && !code.trim().is_empty() {
        true => &code[1..code.len() - 1],
        false => code,
    }
}

/// The format of `n` chars `c` that open an emphasis, and how many of them it takes.
fn emphasis(c: u8, n: usize) -> Option<(UiTextFormatFlags, usize)> {
    match (c, n) {
        (b'~', 2) => Some((UiTextFormat::Strike.into(), 2)),
        (b'=', 2) => Some((UiTextFormat::Highlight.into(), 2)),
        (b'*' | b'_', 1) => Some((UiTextFormat::Italic.into(), 1)),
        (b'*' | b'_', 2) => Some((UiTextFormat::Bold.into(), 2)),
        (b'*' | b'_', 3..) => Some((UiTextFormat::Bold | UiTextFormat::Italic, 3)),
        _ => None,
    }
}

/// The `n` chars `c` at `i` can open an emphasis: a char that isn't a space follows them, and `_` isn't in a word (`snake_case`).
fn can_open(text: &str, i: usize, n: usize, c: u8) -> bool {
    let after = text[i + n..].chars().next().is_some_and(|after| !after.is_whitespace());
    let before = c != b'_' || text[..i].chars().next_back().is_none_or(|before| !before.is_alphanumeric());
    after && before
}

/// The start of the `len` chars `c` that close an emphasis, from `from`: not in a code, after a char that isn't a space.
fn emphasis_close(bytes: &[u8], from: usize, c: u8, len: usize) -> Option<usize> {
    let mut j = from;
    while j < bytes.len() {
        match bytes[j] {
            b'\\' => j += 2,
            b'`' => {
                let n = run(bytes, j, b'`');
                j = code_close(bytes, j + n, n).map_or(j + n, |close| close + n);
            }
            b if b == c => {
                let m = run(bytes, j, c);
                let fits = m == len || (len == 3 && m > 3);
                let before = j > from && !bytes[j - 1].is_ascii_whitespace();
                let after = c != b'_' || bytes.get(j + m).is_none_or(|after| !after.is_ascii_alphanumeric());
                if fits && before && after {
                    return Some(j);
                }
                j += m;
            }
            _ => j += 1,
        }
    }
    None
}

/// `[content](url "title")` at `open` (the `[`): its content, its url, and where it ends.
fn link_at(text: &str, open: usize) -> Option<(&str, &str, usize)> {
    let bytes = text.as_bytes();
    let (mut j, mut depth) = (open + 1, 1);
    loop {
        match *bytes.get(j)? {
            b'\\' => j += 1,
            b'[' => depth += 1,
            b']' => {
                depth -= 1;
                if depth == 0 {
                    break;
                }
            }
            _ => {}
        }
        j += 1;
    }
    let close = j;
    if bytes.get(close + 1) != Some(&b'(') {
        return None;
    }
    let (mut k, mut depth) = (close + 2, 1);
    loop {
        match *bytes.get(k)? {
            b'\\' => k += 1,
            b'(' => depth += 1,
            b')' => {
                depth -= 1;
                if depth == 0 {
                    break;
                }
            }
            _ => {}
        }
        k += 1;
    }
    // Without its title.
    let url = text[close + 2..k].split_whitespace().next().unwrap_or("");
    let url = url.strip_prefix('<').and_then(|url| url.strip_suffix('>')).unwrap_or(url);
    Some((&text[open + 1..close], url, k + 1))
}

/// The end of the url at `i` (`http://`, `https://`), without the punctuation after it (`.`, `)`...).
fn bare_url(text: &str, i: usize) -> Option<usize> {
    let rest = &text[i..];
    let scheme = ["https://", "http://"].into_iter().find(|scheme| rest.starts_with(scheme))?.len();
    let mut end = rest.find(|c: char| c.is_whitespace() || c == '<').unwrap_or(rest.len());
    loop {
        let url = &rest[..end];
        match url.as_bytes().last() {
            Some(b'.' | b',' | b':' | b';' | b'!' | b'?' | b'\'' | b'"' | b'*' | b'_' | b'~') => end -= 1,
            // Without its `(`: `(see https://a.b)`.
            Some(b')') if url.matches('(').count() < url.matches(')').count() => end -= 1,
            _ => break,
        }
    }
    (end > scheme).then_some(i + end)
}

fn is_blank(line: &str) -> bool {
    line.trim().is_empty()
}

/// The width of the spaces at the start of `line` (a tab goes to the next multiple of 4), and the rest.
fn indent(line: &str) -> (usize, &str) {
    let mut width = 0;
    for (i, c) in line.char_indices() {
        match c {
            ' ' => width += 1,
            '\t' => width += 4 - width % 4,
            _ => return (width, &line[i..]),
        }
    }
    (width, "")
}

/// ```` ``` ```` or `~~~`, 3 or more: its char, and how many.
fn fence(line: &str) -> Option<(u8, usize)> {
    let (indent, rest) = indent(line);
    let c = *rest.as_bytes().first()?;
    let n = run(rest.as_bytes(), 0, c);
    (indent < 4 && matches!(c, b'`' | b'~') && n >= 3).then_some((c, n))
}

/// At least `n` chars `c`, alone on the line.
fn closes_fence(line: &str, c: u8, n: usize) -> bool {
    let (indent, rest) = indent(line);
    let m = run(rest.as_bytes(), 0, c);
    indent < 4 && m >= n && is_blank(&rest[m..])
}

fn is_indented_code(line: &str) -> bool {
    indent(line).0 >= 4 && !is_blank(line)
}

/// A line of an indented code block, without its indentation.
fn code_indent(line: &str) -> &str {
    match line.strip_prefix('\t') {
        Some(rest) => rest,
        None => &line[Ord::min(run(line.as_bytes(), 0, b' '), 4)..],
    }
}

/// `## Title`: its level, and its text (without the `#` that close it).
fn heading(line: &str) -> Option<(u8, &str)> {
    let (indent, rest) = indent(line);
    let n = run(rest.as_bytes(), 0, b'#');
    let content = &rest[n..];
    if indent >= 4 || n == 0 || n > 6 || !(content.is_empty() || content.starts_with(char::is_whitespace)) {
        return None;
    }
    let content = content.trim();
    let open = content.trim_end_matches('#');
    let content = match open.is_empty() || open.ends_with(char::is_whitespace) {
        true => open.trim_end(),
        false => content,
    };
    Some((n as u8, content))
}

/// `---`, `***` or `___`, 3 or more, spaces between them allowed.
fn is_rule(line: &str) -> bool {
    let (indent, rest) = indent(line);
    let Some(c @ (b'-' | b'*' | b'_')) = rest.bytes().next() else {
        return false;
    };
    indent < 4 && rest.bytes().filter(|&b| b == c).count() >= 3 && rest.bytes().all(|b| b == c || b == b' ' || b == b'\t')
}

/// The line under a heading: `===` (level 1) or `---` (level 2).
fn setext(line: &str) -> Option<u8> {
    let (indent, rest) = indent(line);
    let rest = rest.trim_end();
    match () {
        _ if indent >= 4 || rest.is_empty() => None,
        _ if rest.bytes().all(|b| b == b'=') => Some(1),
        _ if rest.len() >= 2 && rest.bytes().all(|b| b == b'-') => Some(2),
        _ => None,
    }
}

/// `> > text`: how many `>`, and the text.
fn quote(line: &str) -> (usize, &str) {
    let (mut depth, mut rest) = (0, line);
    loop {
        let (indent, after) = indent(rest);
        match after.strip_prefix('>') {
            Some(after) if indent < 4 => {
                depth += 1;
                rest = after.strip_prefix(' ').unwrap_or(after);
            }
            _ => return (depth, rest),
        }
    }
}

/// `- item`, `* item`, `+ item` or `1. item` (`1) item`): its indentation, its number, and its text.
fn list_item(line: &str) -> Option<(usize, Option<&str>, &str)> {
    let (indent, rest) = indent(line);
    let bytes = rest.as_bytes();
    let (len, number) = match bytes.first()? {
        b'-' | b'*' | b'+' => (1, None),
        b'0'..=b'9' => {
            let digits = run_digits(bytes);
            if digits > 9 || !matches!(bytes.get(digits), Some(b'.' | b')')) {
                return None;
            }
            (digits + 1, Some(&rest[..digits + 1]))
        }
        _ => return None,
    };
    let after = &rest[len..];
    (after.is_empty() || after.starts_with(char::is_whitespace)).then(|| (indent, number, after.trim_start()))
}

fn run_digits(bytes: &[u8]) -> usize {
    bytes.iter().take_while(|b| b.is_ascii_digit()).count()
}

/// `[ ] task` or `[x] task`: if it is checked, and its text.
fn task(content: &str) -> Option<(bool, &str)> {
    let rest = content.strip_prefix('[')?;
    let checked = match rest.as_bytes().first()? {
        b' ' => false,
        b'x' | b'X' => true,
        _ => return None,
    };
    let rest = rest[1..].strip_prefix(']')?;
    (rest.is_empty() || rest.starts_with(char::is_whitespace)).then(|| (checked, rest.trim_start()))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The pieces of a line: their text, their format, and their url.
    struct Pieces {
        allow: UiTextAllowFlags,
        pieces: Vec<(String, UiTextFormatFlags, Option<String>)>,
    }
    impl InlineSink for Pieces {
        fn span(&mut self, text: &str, format: UiTextFormatFlags) {
            self.pieces.push((text.to_owned(), format, None));
        }
        fn link(&mut self, content: &str, url: &str, raw: bool, format: UiTextFormatFlags) {
            let start = self.pieces.len();
            let format = format | UiTextFormat::Link;
            match raw {
                true => self.span(content, format),
                false => parse_inline(content, format, self.allow, self),
            }
            for piece in &mut self.pieces[start..] {
                piece.2 = Some(url.to_owned());
            }
        }
    }
    fn pieces(text: &str, allow: impl Into<UiTextAllowFlags>) -> Vec<(String, UiTextFormatFlags, Option<String>)> {
        let mut pieces = Pieces { allow: allow.into(), pieces: Vec::new() };
        parse_inline(text, UiTextFormatFlags::EMPTY, pieces.allow, &mut pieces);
        pieces.pieces
    }
    fn piece(text: &str, format: impl Into<UiTextFormatFlags>) -> (String, UiTextFormatFlags, Option<String>) {
        (text.to_owned(), format.into(), None)
    }
    fn link(text: &str, format: impl Into<UiTextFormatFlags>, url: &str) -> (String, UiTextFormatFlags, Option<String>) {
        (text.to_owned(), format.into() | UiTextFormat::Link, Some(url.to_owned()))
    }
    const NONE: UiTextFormatFlags = UiTextFormatFlags::EMPTY;

    #[test]
    fn bold_and_italic_with_stars_or_underscores() {
        assert_eq!(pieces("a **b** *c* ***d*** __e__ _f_", UiTextAllow::Markdown), vec![
            piece("a ", NONE),
            piece("b", UiTextFormat::Bold),
            piece(" ", NONE),
            piece("c", UiTextFormat::Italic),
            piece(" ", NONE),
            piece("d", UiTextFormat::Bold | UiTextFormat::Italic),
            piece(" ", NONE),
            piece("e", UiTextFormat::Bold),
            piece(" ", NONE),
            piece("f", UiTextFormat::Italic),
        ]);
    }

    #[test]
    fn an_emphasis_in_another_one() {
        assert_eq!(pieces("**a *b* c**", UiTextAllow::Markdown), vec![
            piece("a ", UiTextFormat::Bold),
            piece("b", UiTextFormat::Bold | UiTextFormat::Italic),
            piece(" c", UiTextFormat::Bold),
        ]);
    }

    #[test]
    fn what_doesnt_open_or_close_is_text() {
        for text in ["2 * 3 * 4", "snake_case_name", "**not closed", "a ** b"] {
            assert_eq!(pieces(text, UiTextAllow::Markdown), vec![piece(text, NONE)], "{text}");
        }
    }

    #[test]
    fn a_code_is_as_it_is() {
        assert_eq!(pieces("`a *b*` c ``d`e``", UiTextAllow::Markdown), vec![
            piece("a *b*", UiTextFormat::Code),
            piece(" c ", NONE),
            piece("d`e", UiTextFormat::Code),
        ]);
    }

    #[test]
    fn an_escaped_char_is_text() {
        let text: String = pieces(r"\*not italic\* \[a\]", UiTextAllow::Markdown).into_iter().map(|(text, format, _)| {
            assert_eq!(format, NONE);
            text
        }).collect();
        assert_eq!(text, "*not italic* [a]");
    }

    #[test]
    fn strike_and_highlight() {
        assert_eq!(pieces("~~a~~ ==b==", UiTextAllow::Markdown), vec![
            piece("a", UiTextFormat::Strike),
            piece(" ", NONE),
            piece("b", UiTextFormat::Highlight),
        ]);
    }

    #[test]
    fn a_link_can_be_clicked_with_url_only() {
        let text = "see [the **site**](https://a.b \"title\") now";
        assert_eq!(pieces(text, UiTextAllow::Markdown | UiTextAllow::Url), vec![
            piece("see ", NONE),
            link("the ", NONE, "https://a.b"),
            link("site", UiTextFormat::Bold, "https://a.b"),
            piece(" now", NONE),
        ]);
        assert_eq!(pieces(text, UiTextAllow::Markdown), vec![
            piece("see ", NONE),
            piece("the ", NONE),
            piece("site", UiTextFormat::Bold),
            piece(" now", NONE),
        ]);
        assert_eq!(pieces("![an image](a.png)", UiTextAllow::Markdown | UiTextAllow::Url), vec![piece("an image", NONE)]);
    }

    #[test]
    fn the_urls_in_a_text_are_links_without_the_punctuation_after_them() {
        assert_eq!(pieces("go (https://x.y/a_b). ok", UiTextAllow::Url), vec![
            piece("go (", NONE),
            link("https://x.y/a_b", NONE, "https://x.y/a_b"),
            piece("). ok", NONE),
        ]);
        assert_eq!(pieces("<https://x.y> *a*", UiTextAllow::Markdown | UiTextAllow::Url), vec![
            link("https://x.y", NONE, "https://x.y"),
            piece(" ", NONE),
            piece("a", UiTextFormat::Italic),
        ]);
        // Not a markdown without it.
        assert_eq!(pieces("*a*", UiTextAllow::Url), vec![piece("*a*", NONE)]);
    }

    #[test]
    fn the_blocks_of_a_line() {
        assert_eq!(heading("## Title ##"), Some((2, "Title")));
        assert_eq!(heading("# A # B"), Some((1, "A # B")));
        assert_eq!(heading("#hashtag"), None);
        assert_eq!(heading("####### seven"), None);
        assert_eq!(list_item("  12. twelve"), Some((2, Some("12."), "twelve")));
        assert_eq!(list_item("- [x] done"), Some((0, None, "[x] done")));
        assert_eq!(list_item("-1 is negative"), None);
        assert_eq!(list_item("**bold**"), None);
        assert_eq!(task("[x] done"), Some((true, "done")));
        assert_eq!(task("[ ] todo"), Some((false, "todo")));
        assert!(is_rule("* * *") && is_rule("---") && !is_rule("--") && !is_rule("- a"));
        assert_eq!((setext("==="), setext("---"), setext("-"), setext("a")), (Some(1), Some(2), None, None));
        assert_eq!(quote(">> a"), (2, "a"));
        assert_eq!(quote("> > - a"), (2, "- a"));
        assert_eq!(fence("```rust"), Some((b'`', 3)));
        assert!(closes_fence("````", b'`', 3) && !closes_fence("``` a", b'`', 3));
        assert_eq!((code_indent("      a"), code_indent("\ta")), ("  a", "a"));
    }

    #[test]
    fn the_levels_of_a_list_follow_its_indentation() {
        let mut list = ListState::default();
        assert_eq!([0, 4, 8, 4, 0, 2].map(|indent| list.level(indent)), [0, 1, 2, 1, 0, 1]);
    }
}
