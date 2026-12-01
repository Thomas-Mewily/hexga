use super::*;

/// Something that evolves over time: an animation, a physic body, a timer...
///
/// `P` is the time step, usually the [`Duration`] since the last update.
pub trait Updatable<P = Duration> {
    fn update(&mut self, dt: P);
}

/// Updates every value with the same time step.
impl<T, P> Updatable<P> for [T]
where
    T: Updatable<P>,
    P: Clone,
{
    fn update(&mut self, dt: P) {
        for value in self.iter_mut() {
            value.update(dt.clone());
        }
    }
}

impl<T, P> Updatable<P> for Option<T>
where
    T: Updatable<P>,
{
    fn update(&mut self, dt: P) {
        if let Some(value) = self {
            value.update(dt);
        }
    }
}
