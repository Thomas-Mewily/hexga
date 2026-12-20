use super::*;

pub mod prelude 
{ 
    pub use super::{
        Tickness,

        TickLine, TickSegment, TickRay, TickLineRange,
        
        TickLine1, TickLine2, TickLine3, TickLine4,
        TickSegment1, TickSegment2, TickSegment3, TickSegment4,
        TickRay1, TickRay2, TickRay3, TickRay4,
        TickLineRange1, TickLineRange2, TickLineRange3, TickLineRange4,
    };
    pub use super::traits::*; 
}
pub mod traits 
{

}

pub type TickLine<T, const N: usize> = Tickness<Line<T,N>, [T;2]>;
pub type TickSegment<T, const N: usize> = Tickness<Segment<T,N>, [T;2]>;
pub type TickRay<T, const N: usize> = Tickness<Ray<T,N>, [T;2]>;
pub type TickLineRange<T, const N: usize> = Tickness<LineRange<T,N>, [T;2]>;

pub type TickUniformLine<T, const N: usize> = Tickness<Line<T,N>, T>;
pub type TickUniformSegment<T, const N: usize> = Tickness<Segment<T,N>, T>;
pub type TickUniformRay<T, const N: usize> = Tickness<Ray<T,N>, T>;
pub type TickUniformLineRange<T, const N: usize> = Tickness<LineRange<T,N>, T>;


pub type TickLine1Of<T> = TickLine<T,1>;
pub type TickLine1 = TickLine1Of<float>;
pub type TickLine1i = TickLine1Of<int>;

pub type TickLine2Of<T> = TickLine<T,2>;
pub type TickLine2 = TickLine2Of<float>;
pub type TickLine2i = TickLine2Of<int>;

pub type TickLine3Of<T> = TickLine<T,3>;
pub type TickLine3 = TickLine3Of<float>;
pub type TickLine3i = TickLine3Of<int>;

pub type TickLine4Of<T> = TickLine<T,4>;
pub type TickLine4 = TickLine4Of<float>;
pub type TickLine4i = TickLine4Of<int>;


pub type TickSegment1Of<T> = TickSegment<T,1>;
pub type TickSegment1 = TickSegment1Of<float>;
pub type TickSegment1i = TickSegment1Of<int>;

pub type TickSegment2Of<T> = TickSegment<T,2>;
pub type TickSegment2 = TickSegment2Of<float>;
pub type TickSegment2i = TickSegment2Of<int>;

pub type TickSegment3Of<T> = TickSegment<T,3>;
pub type TickSegment3 = TickSegment3Of<float>;
pub type TickSegment3i = TickSegment3Of<int>;

pub type TickSegment4Of<T> = TickSegment<T,4>;
pub type TickSegment4 = TickSegment4Of<float>;
pub type TickSegment4i = TickSegment4Of<int>;


pub type TickRay1Of<T> = TickRay<T,1>;
pub type TickRay1 = TickRay1Of<float>;
pub type TickRay1i = TickRay1Of<int>;

pub type TickRay2Of<T> = TickRay<T,2>;
pub type TickRay2 = TickRay2Of<float>;
pub type TickRay2i = TickRay2Of<int>;

pub type TickRay3Of<T> = TickRay<T,3>;
pub type TickRay3 = TickRay3Of<float>;
pub type TickRay3i = TickRay3Of<int>;

pub type TickRay4Of<T> = TickRay<T,4>;
pub type TickRay4 = TickRay4Of<float>;
pub type TickRay4i = TickRay4Of<int>;


pub type TickLineRange1Of<T> = TickLineRange<T,1>;
pub type TickLineRange1 = TickLineRange1Of<float>;
pub type TickLineRange1i = TickLineRange1Of<int>;

pub type TickLineRange2Of<T> = TickLineRange<T,2>;
pub type TickLineRange2 = TickLineRange2Of<float>;
pub type TickLineRange2i = TickLineRange2Of<int>;

pub type TickLineRange3Of<T> = TickLineRange<T,3>;
pub type TickLineRange3 = TickLineRange3Of<float>;
pub type TickLineRange3i = TickLineRange3Of<int>;

pub type TickLineRange4Of<T> = TickLineRange<T,4>;
pub type TickLineRange4 = TickLineRange4Of<float>;
pub type TickLineRange4i = TickLineRange4Of<int>;


pub type TickUniformLine1Of<T> = TickUniformLine<T,1>;
pub type TickUniformLine1 = TickUniformLine1Of<float>;
pub type TickUniformLine1i = TickUniformLine1Of<int>;

pub type TickUniformLine2Of<T> = TickUniformLine<T,2>;
pub type TickUniformLine2 = TickUniformLine2Of<float>;
pub type TickUniformLine2i = TickUniformLine2Of<int>;

pub type TickUniformLine3Of<T> = TickUniformLine<T,3>;
pub type TickUniformLine3 = TickUniformLine3Of<float>;
pub type TickUniformLine3i = TickUniformLine3Of<int>;

pub type TickUniformLine4Of<T> = TickUniformLine<T,4>;
pub type TickUniformLine4 = TickUniformLine4Of<float>;
pub type TickUniformLine4i = TickUniformLine4Of<int>;


pub type TickUniformSegment1Of<T> = TickUniformSegment<T,1>;
pub type TickUniformSegment1 = TickUniformSegment1Of<float>;
pub type TickUniformSegment1i = TickUniformSegment1Of<int>;

pub type TickUniformSegment2Of<T> = TickUniformSegment<T,2>;
pub type TickUniformSegment2 = TickUniformSegment2Of<float>;
pub type TickUniformSegment2i = TickUniformSegment2Of<int>;

pub type TickUniformSegment3Of<T> = TickUniformSegment<T,3>;
pub type TickUniformSegment3 = TickUniformSegment3Of<float>;
pub type TickUniformSegment3i = TickUniformSegment3Of<int>;

pub type TickUniformSegment4Of<T> = TickUniformSegment<T,4>;
pub type TickUniformSegment4 = TickUniformSegment4Of<float>;
pub type TickUniformSegment4i = TickUniformSegment4Of<int>;


pub type TickUniformRay1Of<T> = TickUniformRay<T,1>;
pub type TickUniformRay1 = TickUniformRay1Of<float>;
pub type TickUniformRay1i = TickUniformRay1Of<int>;

pub type TickUniformRay2Of<T> = TickUniformRay<T,2>;
pub type TickUniformRay2 = TickUniformRay2Of<float>;
pub type TickUniformRay2i = TickUniformRay2Of<int>;

pub type TickUniformRay3Of<T> = TickUniformRay<T,3>;
pub type TickUniformRay3 = TickUniformRay3Of<float>;
pub type TickUniformRay3i = TickUniformRay3Of<int>;

pub type TickUniformRay4Of<T> = TickUniformRay<T,4>;
pub type TickUniformRay4 = TickUniformRay4Of<float>;
pub type TickUniformRay4i = TickUniformRay4Of<int>;


pub type TickUniformLineRange1Of<T> = TickUniformLineRange<T,1>;
pub type TickUniformLineRange1 = TickUniformLineRange1Of<float>;
pub type TickUniformLineRange1i = TickUniformLineRange1Of<int>;

pub type TickUniformLineRange2Of<T> = TickUniformLineRange<T,2>;
pub type TickUniformLineRange2 = TickUniformLineRange2Of<float>;
pub type TickUniformLineRange2i = TickUniformLineRange2Of<int>;

pub type TickUniformLineRange3Of<T> = TickUniformLineRange<T,3>;
pub type TickUniformLineRange3 = TickUniformLineRange3Of<float>;
pub type TickUniformLineRange3i = TickUniformLineRange3Of<int>;

pub type TickUniformLineRange4Of<T> = TickUniformLineRange<T,4>;
pub type TickUniformLineRange4 = TickUniformLineRange4Of<float>;
pub type TickUniformLineRange4i = TickUniformLineRange4Of<int>;


/* 
// Tickness: like a radius vs square/stop net.
// also for Line/Segement/Ray... Tickness for every dot ?
*/

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct Tickness<V,T> 
{ 
    pub value: V,
    pub radius: T 
}

impl<V,T>  Deref for Tickness<V,T> 
{
    type Target = V;

    #[inline]
    fn deref(&self) -> &Self::Target {
        &self.value
    }
}
impl<V,T> DerefMut for Tickness<V,T> 
{
    #[inline]
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.value
    }
}
impl<V,T> Tickness<V,T>
{
    pub const fn from_value(value: V) -> Self where T: Zero { Self { value, radius: T::ZERO } }
    pub const fn new(value: V, radius: T) -> Self { Self { value, radius } }
    pub fn with_tickness(mut self, radius: T) -> Self { self.radius = radius; self }
}
impl<V,T> Tickness<V,[T;2]>
{
    pub const fn swap_radius(&mut self)
    {
        <[T]>::swap(&mut self.radius, 0, 1);
    }

    pub fn radius_from(self) -> T where T: Copy { self.radius[0] }
    pub fn radius_to(self) -> T where T: Copy { self.radius[1] }

    pub fn set_radius_from(&mut self, value: T) { self.radius[0] = value; }
    pub fn set_radius_to(&mut self, value: T) { self.radius[1] = value; }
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
                    Self { value: value.into(), radius: K::ZERO }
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
pub struct Ticknessquare<T>(pub T);
*/

/// The position of the value: the tickness does not move it.
impl<V, K, T, const N: usize> GetPosition<T, N> for Tickness<V, K>
where
    V: GetPosition<T, N>,
    T: Copy,
{
    fn pos(&self) -> Vector<T, N> {
        self.value.pos()
    }
}
impl<V, K, T, const N: usize> SetPosition<T, N> for Tickness<V, K>
where
    V: SetPosition<T, N>,
    T: Copy,
{
    fn set_pos(&mut self, pos: Vector<T, N>) -> bool {
        self.value.set_pos(pos)
    }
}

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
        self.swap_radius();
    }

    fn reflect_from(&mut self) {
        self.value.reflect_from();
        self.swap_radius();
    }

    fn reflect_to(&mut self) {
        self.value.reflect_to();
        self.swap_radius();
    }
}


//pub type TickLine<T,N> = Tickness<Line<T,N>,T>;

// Todo impl stuff for it