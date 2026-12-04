draw.rs put the common draw impl inside a module, to keep the trait and default engine impl separated. Also prefix them by Draw, ex Circle => DrawCircle. Also introduce new type for them in hexga_math:
Introduce a 


#[math_vec]

struct Line<T,const N: usize> { pub from: Vector<T,N>, pub  to: Vector<T,N> }; // infinite in both side 
#[math_vec]

struct Ray<T,const N: usize> { pub  from: Vector<T,N>, pub  to: Vector<T,N> }; ; // from a, direction to b with unlimited to B
#[math_vec]

struct Segment<T,const N: usize> { pub from: Vector<T,N>, pub  to: Vector<T,N> }; ; // bound in 2 edge


```rust
pub enum EdgeBound {
    Included,
    Unbounded, // infinite
}

```
struct LineEdge
{
// deref+deref_mut into the pos
pub pos: Vector<T,N>,
bounded: EdgeBound,
}

struct LineBound<T,N>
{
     pub from: LineEdge<T,N>, pub to LineEdge<T,N>
}

make some trait to share common behavior 


pub type Circle<T,N> = CircleOf<T,T,N>;
pub type Ellipse<T,N> = CircleOf<T,Vector<T,N>,N>;
struct CircleOf<T,R,N>
{
     pub center<T,N>
    pub radus: R // eiher T for circle, or Vector<T,N> for ellipse
}


Also make a new type of rectangle called RectangleBound<T,N> { min: Vector<T,N>, max: Vector<T,N>}










also make a Tick<V,T>{pub value: tickness: T}

// to also support collision/nearest point from point/line/ray etc...

Tick<Line,float>::new(Line::default()).with_tickness(1.)

Todo: iterate "face" for N dim ?


In Math make a new struct also make a Tickness<V,T>{pub value: tickness: T}

// to also support collision/nearest point from point/line/ray etc...

Tickness<Line,float>::new(Line::default()).with_tickness(1.)

Use tickness for DrawLine

/// A segment between two points, with a thickness.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DrawLineOf< {
    pub segment: Tickness<,
    pub thickness: float,
    pub color: Color,
}

Draw

generic Line/Segemetn (not LineBound but add a policy if runtime of static)

LineBound add => a policy if runtime bound or static generic.

Tickness

DrawLine should contains a Tick<Line> + Color (ie use the Tickness defined in math)

make a generic DrawLineBound<Policty>

