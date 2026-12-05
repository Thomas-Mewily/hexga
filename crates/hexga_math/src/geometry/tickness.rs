use super::*;

pub mod prelude { pub use super::traits::*; }
pub mod traits {}

/*
pub type TickLine<T, const N: usize> = Tickness<Line<T,N>, [T;2]>;
pub type TickSegment<T, const N: usize> = Tickness<Segment<T,N>, [T;2]>;
pub type TickRay<T, const N: usize> = Tickness<Ray<T,N>, [T;2]>;
*/

/* 
// Tickness: like a radius vs square/stop net.
// also for Line/Segement/Ray... Tickness for every dot ?
*/

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct Tickness<V,T> 
{ 
    pub value: V,
    // Tickness is defined a extra value outside the current shape. Can be seen as extend for Rectangle. (the tickness is inly outside the rectangle, always go aways from the original shape)
    // For Vector/Line/Ray/Segment, can be seen like a radius.
    pub tickness: T 
}

impl<V,T>  Deref for Tickness<V,T> 
{
    type Target = V;

    fn deref(&self) -> &Self::Target {
        &self.value
    }
}
impl<V,T> DerefMut for Tickness<V,T> 
{
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.value
    }
}
impl<V,T> Tickness<V,T>
{
    pub fn with_tickness(mut self, tickness: T) -> Self { self.tickness = tickness; self }
}
impl<V,T> Tickness<V,[T;2]>
{
    pub const fn swap_tickness(&mut self)
    {
        <[T]>::swap(&mut self.tickness, 0, 1);
    }

    pub fn tickness_from(self) -> T where T: Copy { self.tickness[0] }
    pub fn tickness_to(self) -> T where T: Copy { self.tickness[1] }

    pub fn set_tickness_from(&mut self, value: T) { self.tickness[0] = value; }
    pub fn set_tickness_to(&mut self, value: T) { self.tickness[1] = value; }
}

/// A line kind without tickness (zero tickness).
macro_rules! impl_tickness_from_line {
    ($($shape:ident),*) => {
        $(
            impl<V, K, T, const N: usize> From<$shape<T, N>> for Tickness<V, K>
            where
                V: From<$shape<T, N>>,
                K: Zero,
            {
                fn from(value: $shape<T, N>) -> Self {
                    Self { value: value.into(), tickness: K::ZERO }
                }
            }
        )*
    };
}
impl_tickness_from_line!(Line, Ray, Segment);

/// Drops the tickness.
impl<V, K, T, const N: usize> From<Tickness<V, K>> for line::LineRange<T, N>
where
    V: Into<line::LineRange<T, N>>,
{
    fn from(value: Tickness<V, K>) -> Self {
        value.value.into()
    }
}

/*
/// Ex: for a point, the tickness expend to form a circle
pub struct TicknessRadius<T>(pub T);
/// Ex: for a point, the tickness expend to form a rectangle
pub struct TicknesSquare<T>(pub T);
*/

impl<V,T, const N: usize> LineBounds<T,N> for Tickness<V,T> where V: LineBounds<T,N>, T: Number
{
    fn start_bound(&self) -> line::LineBound<T,N> {
        self.value.start_bound()
    }

    fn end_bound(&self) -> line::LineBound<T,N> {
        self.value.end_bound()
    }
}
impl<V,T, const N: usize> LineBounds<T,N> for Tickness<V,[T;2]> where V: LineBounds<T,N>, T: Number

{
    fn start_bound(&self) -> line::LineBound<T,N> {
        self.value.start_bound()
    }

    fn end_bound(&self) -> line::LineBound<T,N> {
        self.value.end_bound()
    }
}

impl<V,T, const N: usize> SetLineBounds<T,N> for Tickness<V,T> where V: SetLineBounds<T,N>, T: Number
{
    fn set_from_pos(&mut self, from_pos: Vector<T, N>) {
        self.value.set_from_pos(from_pos);
    }

    fn set_to_pos(&mut self, to_pos: Vector<T, N>) {
        self.value.set_to_pos(to_pos);
    }
}
impl<V,T, const N: usize> SetLineBounds<T,N> for Tickness<V,[T;2]> where V: SetLineBounds<T,N>, T: Number
{
    fn set_from_pos(&mut self, from_pos: Vector<T, N>) {
        self.value.set_from_pos(from_pos);
    }

    fn set_to_pos(&mut self, to_pos: Vector<T, N>) {
        self.value.set_to_pos(to_pos);
    }

    fn swap(&mut self) {
        self.value.swap();
        self.swap_tickness();
    }

    fn reflect_from(&mut self) {
        self.value.reflect_from();
        self.swap_tickness();
    }

    fn reflect_to(&mut self) {
        self.value.reflect_to();
        self.swap_tickness();
    }
}


//pub type TickLine<T,N> = Tickness<Line<T,N>,T>;

// Todo impl stuff for it