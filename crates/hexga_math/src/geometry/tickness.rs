use super::*;

pub mod prelude { pub use super::traits::*; }
pub mod traits {}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct Tickness<V,T> 
{ 
    pub value: V, 
    pub tickness: T 
}


//pub type TickLine<T,N> = Tickness<Line<T,N>,T>;

// Todo impl stuff for it