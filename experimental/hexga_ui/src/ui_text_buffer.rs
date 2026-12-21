//! [`UiTextBuffer`]: the texts formatted in a frame, one after the other in a single string.
use super::*;
use std::fmt::{self, Display};
use std::sync::Arc;

/// A text for the elements of the ui, formatted without allocating a `String`: the same as [`format_args!`].
///
/// ```ignore
/// ui.ui_text(ui_format!("{score} points"));
/// ```
#[macro_export]
macro_rules! ui_format {
    ($($arg:tt)*) => { ::core::format_args!($($arg)*) };
}

/// The texts formatted in a frame, one after the other in a single string: cleared at each frame, with its memory kept. So
/// formatting a text doesn't allocate once the string is big enough for a frame.
///
/// Write in it with [`UiDrawer::ui_str`] or [`UiDrawer::ui_format`], and read it with [`Self::get`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct UiTextBuffer {
    text: String,
    frame: FrameIndex,
}
impl UiTextBuffer {
    pub const fn new() -> Self {
        Self { text: String::new(), frame: 0 }
    }
    /// Forgets the texts of the frame, and keeps the memory. Their [`UiStrID`] are now expired.
    pub fn clear(&mut self) {
        self.frame = self.frame.wrapping_add(1);
        self.text.clear();
    }
    /// Writes a text with `f`. If it fails, the text is what was written before the error.
    pub fn format(&mut self, f: impl FnOnce(&mut UiWriter<'_>) -> fmt::Result) -> UiStrID {
        let start = self.text.len();
        let _ = f(&mut UiWriter { text: &mut self.text, start });
        UiStrID(UiStrSource::Frame { frame: self.frame, start, end: self.text.len() })
    }
    /// Writes a text, if it isn't already there.
    pub fn write<T: UiFormat + ?Sized>(&mut self, text: &T) -> UiStrID {
        text.format_in(self)
    }
    /// The text of `id`. Empty if it is expired: written in a previous frame.
    pub fn get<'a>(&'a self, id: &'a UiStrID) -> &'a str {
        self.try_get(id).unwrap_or("")
    }
    /// The text of `id`. `None` if it is expired: written in a previous frame.
    pub fn try_get<'a>(&'a self, id: &'a UiStrID) -> Option<&'a str> {
        match &id.0 {
            UiStrSource::Static(text) => Some(text),
            UiStrSource::Shared(text) => Some(text),
            UiStrSource::Frame { frame, start, end } if *frame == self.frame => self.text.get(*start..*end),
            UiStrSource::Frame { .. } => None,
        }
    }
    /// Takes the texts, to read them while the drawer is used, then put them back. What is written meanwhile goes in another
    /// frame index, so it can't be confused with them: it is expired once they are back.
    pub(crate) fn lend(&mut self) -> Self {
        let frame = !self.frame;
        std::mem::replace(self, Self { text: String::new(), frame })
    }
}

/// Writes a text in the [`UiTextBuffer`] of the frame: `write!(writer, "{score} points")`. See [`UiDrawer::ui_format`].
#[derive(Debug)]
pub struct UiWriter<'a> {
    text: &'a mut String,
    start: usize,
}
impl UiWriter<'_> {
    /// What was written in this text.
    pub fn as_str(&self) -> &str {
        &self.text[self.start..]
    }
    /// Used by `write!`, without importing [`std::fmt::Write`].
    pub fn write_fmt(&mut self, args: fmt::Arguments<'_>) -> fmt::Result {
        fmt::Write::write_fmt(self.text, args)
    }
}
impl fmt::Write for UiWriter<'_> {
    fn write_str(&mut self, text: &str) -> fmt::Result {
        self.text.write_str(text)
    }
}

/// A text, cheap to copy, for any element. Either:
///
/// - written in the [`UiTextBuffer`] of the frame ([`UiDrawer::ui_str`], [`UiDrawer::ui_format`]): it expires at the end of the
///   frame, and is then empty.
/// - a `&'static str` (`UiStrID::from("Play")`): not copied in the buffer, and never expires.
/// - an `Arc<str>` (`UiStrID::from(name)`): shared, not copied in the buffer, and never expires.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct UiStrID(UiStrSource);
impl CloneHandle for UiStrID {}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
enum UiStrSource {
    Static(&'static str),
    Shared(Arc<str>),
    Frame { frame: FrameIndex, start: usize, end: usize },
}
impl UiStrID {
    pub const EMPTY: Self = Self::from_static("");

    /// Not copied, and never expires.
    pub const fn from_static(text: &'static str) -> Self {
        Self(UiStrSource::Static(text))
    }
    /// The text, if it was made from a `&'static str`.
    pub const fn as_static(&self) -> Option<&'static str> {
        match self.0 {
            UiStrSource::Static(text) => Some(text),
            UiStrSource::Shared(_) | UiStrSource::Frame { .. } => None,
        }
    }
    /// The text, if it isn't in the buffer of the frame: it never expires.
    pub fn as_persistent(&self) -> Option<&str> {
        match &self.0 {
            UiStrSource::Static(text) => Some(text),
            UiStrSource::Shared(text) => Some(text),
            UiStrSource::Frame { .. } => None,
        }
    }
}
impl Default for UiStrID {
    fn default() -> Self {
        Self::EMPTY
    }
}
impl From<&'static str> for UiStrID {
    fn from(text: &'static str) -> Self {
        Self::from_static(text)
    }
}
impl From<Arc<str>> for UiStrID {
    fn from(text: Arc<str>) -> Self {
        Self(UiStrSource::Shared(text))
    }
}

/// A text for the elements: everything that is [`Display`] (a `&str`, a number, `ui_format!("{score} points")`...), or a
/// [`UiStrID`].
pub trait UiFormat {
    /// Writes it in `buffer`, if it isn't already a [`UiStrID`].
    fn format_in(&self, buffer: &mut UiTextBuffer) -> UiStrID;
}
impl<T: Display + ?Sized> UiFormat for T {
    fn format_in(&self, buffer: &mut UiTextBuffer) -> UiStrID {
        buffer.format(|writer| write!(writer, "{self}"))
    }
}
impl UiFormat for UiStrID {
    fn format_in(&self, _: &mut UiTextBuffer) -> UiStrID {
        self.clone_handle()
    }
}
impl UiFormat for &UiStrID {
    fn format_in(&self, _: &mut UiTextBuffer) -> UiStrID {
        self.clone_handle()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn texts_follow_each_other() {
        let mut buffer = UiTextBuffer::new();
        let points = 12;
        let score = buffer.write(&ui_format!("{points} points"));
        let name = buffer.write("été");
        let list = buffer.format(|writer| {
            for i in 0..3 {
                if !writer.as_str().is_empty() {
                    write!(writer, ", ")?;
                }
                write!(writer, "{i}")?;
            }
            Ok(())
        });
        assert_eq!(buffer.get(&score), "12 points");
        assert_eq!(buffer.get(&name), "été");
        assert_eq!(buffer.get(&list), "0, 1, 2");
        // Already written.
        assert_eq!(buffer.write(&score), score);
    }

    #[test]
    fn a_text_expires_and_the_memory_is_kept() {
        let mut buffer = UiTextBuffer::new();
        let old = buffer.write("a first frame, long enough");
        let memory = buffer.get(&old).as_ptr();
        buffer.clear();
        let new = buffer.write("the second frame");
        assert_eq!(buffer.get(&new).as_ptr(), memory);
        assert_eq!(buffer.get(&new), "the second frame");
        assert_eq!(buffer.get(&old), "");
        assert_eq!(buffer.try_get(&old), None);
    }

    #[test]
    fn a_static_text_is_not_copied_and_never_expires() {
        let mut buffer = UiTextBuffer::new();
        let play = UiStrID::from("Play");
        assert_eq!(buffer.write(&play), play);
        assert!(buffer.text.is_empty());
        buffer.clear();
        assert_eq!(buffer.try_get(&play), Some("Play"));
    }

    #[test]
    fn a_shared_text_is_not_copied_and_never_expires() {
        let mut buffer = UiTextBuffer::new();
        let name: Arc<str> = "Ferris".into();
        let id = buffer.write(&UiStrID::from(name.clone_handle()));
        assert!(buffer.text.is_empty());
        buffer.clear();
        assert_eq!(buffer.get(&id).as_ptr(), name.as_ptr());
        assert_eq!(buffer.write(&&id), id);
    }

    #[test]
    fn a_text_written_while_the_others_are_lent_is_not_confused_with_them() {
        let mut buffer = UiTextBuffer::new();
        let first = buffer.write("first");
        let lent = buffer.lend();
        let meanwhile = buffer.write("other");
        assert_eq!((lent.get(&first), buffer.get(&meanwhile)), ("first", "other"));
        buffer = lent;
        assert_eq!((buffer.get(&first), buffer.get(&meanwhile)), ("first", ""));
    }
}
