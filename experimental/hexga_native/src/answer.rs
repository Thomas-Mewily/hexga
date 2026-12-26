//! The answer of a dialog, that comes later: [`DialogAnswer`].
use super::*;
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Waker};

/// Called each time a dialog answers (see [`Native::set_on_answer`]).
static ON_ANSWER: Mutex<Option<fn()>> = Mutex::new(None);

pub(crate) fn set_on_answer(on_answer: Option<fn()>) {
    *ON_ANSWER.lock().unwrap_or_else(|poisoned| poisoned.into_inner()) = on_answer;
}

/// The answer of a dialog (see [`Native::open_file`]...), that comes later: the dialog stays open while the app keeps
/// running.
///
/// Ask for it each frame with [`Self::take`], or `.await` it (in `#[hexga_engine::main]`, the frames are not drawn while
/// waiting).
///
/// The default one asks nothing: no dialog is open, and it never answers.
///
/// ```ignore
/// let mut open = DialogAnswer::default();
/// loop {
///     AppLoop.next_frame().await;
///     if Input.is_pressed(KeyCode::O) && !open.is_waiting() {
///         open = Native.open_file(FileDialog::new());
///     }
///     if let Some(path) = open.take() {
///         info!("picked {}", path.display());
///     }
/// }
/// ```
#[must_use = "the answer of the dialog is lost if it is dropped"]
pub struct DialogAnswer<T> {
    /// `None`: no dialog, or the answer was taken.
    slot: Option<Arc<Mutex<Slot<T>>>>,
}

/// Shared by the answer and the dialog.
struct Slot<T> {
    /// `None` while the dialog is open. `Some(None)`: cancelled.
    answer: Option<Option<T>>,
    /// The task awaiting the answer.
    waker: Option<Waker>,
}

impl<T> Default for DialogAnswer<T> {
    fn default() -> Self {
        Self { slot: None }
    }
}

impl<T> Debug for DialogAnswer<T> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match (&self.slot, self.is_waiting()) {
            (None, _) => write!(f, "DialogAnswer(nothing)"),
            (Some(_), true) => write!(f, "DialogAnswer(waiting)"),
            (Some(_), false) => write!(f, "DialogAnswer(answered)"),
        }
    }
}

impl<T> DialogAnswer<T> {
    /// A dialog is open: no answer yet, and [`Self::take`] gives nothing.
    pub fn is_waiting(&self) -> bool {
        self.slot.as_ref().is_some_and(|slot| lock(slot).answer.is_none())
    }

    /// The answer, the first time it is asked after the dialog closed. Nothing while it is open, if it was cancelled, or if
    /// it was already taken.
    ///
    /// Once the dialog closed (even cancelled), it is not [waiting](Self::is_waiting) anymore.
    pub fn take(&mut self) -> Option<T> {
        self.take_answer().flatten()
    }

    /// Like [`Self::take`], also when the dialog is cancelled: `Some(None)` then. Nothing while it is open, or if the answer
    /// was already taken.
    ///
    /// ```ignore
    /// match open.take_answer() {
    ///     Some(Some(path)) => info!("picked {}", path.display()),
    ///     Some(None) => info!("cancelled"),
    ///     None => {} // open, or no dialog
    /// }
    /// ```
    pub fn take_answer(&mut self) -> Option<Option<T>> {
        let answer = lock(self.slot.as_ref()?).answer.take()?;
        self.slot = None;
        Some(answer)
    }

    /// Already answered: there is no dialog to wait for.
    #[cfg(any(target_arch = "wasm32", target_os = "android", not(feature = "dialog")))]
    pub(crate) fn answered(answer: Option<T>) -> Self {
        Self { slot: Some(Arc::new(Mutex::new(Slot { answer: Some(answer), waker: None }))) }
    }

    /// An answer to come, and what the dialog gives it with.
    #[cfg_attr(any(not(feature = "dialog"), target_os = "android"), allow(dead_code))]
    pub(crate) fn channel() -> (DialogReply<T>, Self) {
        let slot = Arc::new(Mutex::new(Slot { answer: None, waker: None }));
        (DialogReply { slot: slot.clone() }, Self { slot: Some(slot) })
    }
}

/// `None` if the dialog was cancelled. Right away for the default one (no dialog).
impl<T> Future for DialogAnswer<T> {
    type Output = Option<T>;

    fn poll(mut self: Pin<&mut Self>, ctx: &mut Context<'_>) -> Poll<Option<T>> {
        let Some(slot) = &self.slot else {
            return Poll::Ready(None);
        };
        let mut slot = lock(slot);
        match slot.answer.take() {
            Some(answer) => {
                drop(slot);
                self.slot = None;
                Poll::Ready(answer)
            }
            None => {
                slot.waker = Some(ctx.waker().clone());
                Poll::Pending
            }
        }
    }
}

/// Gives the answer of a dialog to its [`DialogAnswer`]. Dropped without [`Self::send`] (if the dialog failed): cancelled.
#[cfg_attr(any(not(feature = "dialog"), target_os = "android"), allow(dead_code))]
pub(crate) struct DialogReply<T> {
    slot: Arc<Mutex<Slot<T>>>,
}

#[cfg_attr(any(not(feature = "dialog"), target_os = "android"), allow(dead_code))]
impl<T> DialogReply<T> {
    /// `None` if the dialog was cancelled.
    pub(crate) fn send(self, answer: Option<T>) {
        self.answer(answer);
    }

    fn answer(&self, answer: Option<T>) {
        let waker = {
            let mut slot = lock(&self.slot);
            if slot.answer.is_some() {
                return;
            }
            slot.answer = Some(answer);
            slot.waker.take()
        };
        if let Some(waker) = waker {
            waker.wake();
        }
        let on_answer = *ON_ANSWER.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        if let Some(on_answer) = on_answer {
            on_answer();
        }
    }
}

impl<T> Drop for DialogReply<T> {
    fn drop(&mut self) {
        self.answer(None);
    }
}

/// Also if a thread panicked with it: the answer is still there.
fn lock<T>(slot: &Mutex<Slot<T>>) -> std::sync::MutexGuard<'_, Slot<T>> {
    slot.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_default_answer_never_comes() {
        let mut answer = DialogAnswer::<u32>::default();
        assert!(!answer.is_waiting());
        assert_eq!(answer.take(), None);
    }

    #[test]
    fn the_answer_is_taken_once() {
        let (reply, mut answer) = DialogAnswer::channel();
        assert!(answer.is_waiting());
        assert_eq!(answer.take(), None);
        reply.send(Some(4));
        assert!(!answer.is_waiting());
        assert_eq!(answer.take(), Some(4));
        assert_eq!(answer.take(), None);
    }

    #[test]
    fn a_dropped_reply_cancels_the_dialog() {
        let (reply, mut answer) = DialogAnswer::<u32>::channel();
        drop(reply);
        assert!(!answer.is_waiting());
        assert_eq!(answer.take(), None);
    }

    #[test]
    fn a_cancelled_dialog_is_told_apart_from_an_open_one() {
        let (reply, mut answer) = DialogAnswer::<u32>::channel();
        assert_eq!(answer.take_answer(), None);
        reply.send(None);
        assert_eq!(answer.take_answer(), Some(None));
        assert_eq!(answer.take_answer(), None);
    }

    #[test]
    fn awaiting_gives_the_answer() {
        let (reply, mut answer) = DialogAnswer::channel();
        let mut ctx = Context::from_waker(Waker::noop());
        assert_eq!(Pin::new(&mut answer).poll(&mut ctx), Poll::Pending);
        reply.send(Some("picked"));
        assert_eq!(Pin::new(&mut answer).poll(&mut ctx), Poll::Ready(Some("picked")));
        assert_eq!(Pin::new(&mut DialogAnswer::<u32>::default()).poll(&mut ctx), Poll::Ready(None));
    }
}
