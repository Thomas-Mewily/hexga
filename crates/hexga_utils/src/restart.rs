/// Something that can be played again from its start: an animation, a timer...
pub trait Restart {
    fn restart(&mut self);
}

/// Restarts every value.
impl<T: Restart> Restart for [T] {
    fn restart(&mut self) {
        self.iter_mut().for_each(Restart::restart);
    }
}

impl<T: Restart> Restart for Option<T> {
    fn restart(&mut self) {
        if let Some(value) = self {
            value.restart();
        }
    }
}
