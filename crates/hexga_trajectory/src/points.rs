//! Where the points of a [`Trajectory`] are stored: [`TrajectoryPoints`].
use super::*;

/// The points of a [`Trajectory`], in any container: a [`Vec`], an array, a slice, a `Box`, or a reference to one of them. They are
/// [`TrajectoryPoint`]s, or only positions.
///
/// ```rust
/// use hexga_math::prelude::*;
/// use hexga_trajectory::prelude::*;
/// // Not copied: the triangle is still the owner of its points.
/// let triangle = [vec2(0., 0.), vec2(4., 0.), vec2(0., 3.)];
/// let outline = Trajectory::over(&triangle).with_closed(true);
/// assert_eq!(outline.lap_length(), 12.);
/// ```
pub trait TrajectoryPoints<T, const N: usize> {
    fn nb_point(&self) -> usize;
    /// The point `i`, less than [`Self::nb_point`].
    fn point(&self, i: usize) -> TrajectoryPoint<T, N>;
}

macro_rules! impl_trajectory_points {
    ($($point:ident),*) => {
        $(
            impl<T: Copy, const N: usize> TrajectoryPoints<T, N> for [$point<T, N>] {
                fn nb_point(&self) -> usize {
                    self.len()
                }
                fn point(&self, i: usize) -> TrajectoryPoint<T, N> {
                    self[i].into()
                }
            }
            impl<T: Copy, const N: usize, const M: usize> TrajectoryPoints<T, N> for [$point<T, N>; M] {
                fn nb_point(&self) -> usize {
                    M
                }
                fn point(&self, i: usize) -> TrajectoryPoint<T, N> {
                    self[i].into()
                }
            }
            impl<T: Copy, const N: usize> TrajectoryPoints<T, N> for Vec<$point<T, N>> {
                fn nb_point(&self) -> usize {
                    self.len()
                }
                fn point(&self, i: usize) -> TrajectoryPoint<T, N> {
                    self[i].into()
                }
            }
        )*
    };
}
impl_trajectory_points!(Vector, TrajectoryPoint);

macro_rules! impl_trajectory_points_pointer {
    ($($pointer:ty),*) => {
        $(
            impl<T, const N: usize, C: TrajectoryPoints<T, N> + ?Sized> TrajectoryPoints<T, N> for $pointer {
                fn nb_point(&self) -> usize {
                    (**self).nb_point()
                }
                fn point(&self, i: usize) -> TrajectoryPoint<T, N> {
                    (**self).point(i)
                }
            }
        )*
    };
}
impl_trajectory_points_pointer!(&C, Box<C>, std::rc::Rc<C>, std::sync::Arc<C>);
