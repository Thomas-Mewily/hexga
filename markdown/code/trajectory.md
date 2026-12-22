Make a new crate hexga_curve ? hexga_trajectory (idk about the name).
Should depend on hexga_math.

Should expose a struct for Trajectory/Path (idk how to name it, I like path but i already use it for IO. You can use a better name if needed).

A trajectory is a set of point to reach, that also explain how to interpolate betwen them.

For interpolation, support:
- support linear, 
- projected (x than y than z. support inverse order z, y, z... support from most initial longuest/smallest axis to smaller axis distance. support also longuest/smalle axis in real time
- bezier / spline ? At least some where the derivative is contiunous.
- any other good idea about how to interpolate it, idk.

It definitely possible to have 
- non continuous stuff (ie, when a point is reached, teleport to another optional point. if not set continue to the current point).
- infinite stuff (like looping), or looping N time

trajectory should also support the length, getting a point from a distance from a point to that curve, from a coef (for infinite loop, the infinite loop is considered finite for the coef, even too it is'nt), getting the nerasted point/distance point from another external point, getting a coef from a point...

Should be generic over what is stored (T) and the dimension N.

should also expose an point to that curve iterator over curve than impl IteratorStep.
This iterator should also expose fn for the direction/tangent and the normal/perpendicular 

the lib that contains IteratorStep should also contains stuff for iterating in ping pong mode for ex. make some custom struct that is a point inside a curve (no reference/the struct don't know on which curve it is passed by reference I guess every time) and it should expose some basic stuff like going to another point of the curve (if not on the curve find the nearest point of the curve) idk. Useful for the example. 

Try to use reuse or move/edit  stuff in common crate if needed (maybe like

#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize), serde(rename_all = "snake_case"))]
pub enum Interpolation<E = Easing> {
    /// Each value is shown during its duration, like [`Step`].
    #[default]
    Step,
    /// From a value to the next one, along an easing ([`Easing::Linear`] for a constant speed).
    Lerp(E),
    /// A smooth curve through every value (a cubic Bézier, whose handles come from the previous and the next values:
    /// a Catmull-Rom spline), so the speed doesn't change abruptly at a keyframe.
    Bezier,
} 

idk )


Make some exemple about those using hexga_engine.


important: There should be a trait for ITrajectory (idk how to name it) with fn for that (that way everything can be lazy, including calculating the next position).


also in hexga engine/hexga ui, it should be easy to draw a font that follow a curve.
It's exactly the same as drawing inside a rectangle, except the draw text inside a rectangle should generate a struct that impl ITrajectory that expose the path to draw letter (left to right, then wrap.)

make some exemple were you draw text arround a cricle for example.


Also make another example, where a squared texture @rock.png is draw into a path/curve, trying to follow the mouse position. 


But the way the texture/quad is draw is from another method that take the path/curve, take a precision for how many rectangle (deformed. 0 = regular texture just 2 arrow from the path. basically for drawing it at  a given position p to a cursive, with a width w, query tho that curve the point for the left at p - width /2 and use that point and use the cursve normal to calculate the height point. p + width /2 for the right, also use the normal for the height point. The precision is here to know how many time it need to be splitted. 0 = regular "quad" (2 triangle, not really a rectange/square because it is deformed)), and draw it. There should also be a coef to lerp the normal and at the curve and the orignal normal of the drawed sprite. The thing used to draw it should be part of the api to render stuff.

The way the texture is center onto the curve is determined by an coef (0 = center, 1 = on top, -1 inside the curve). This coef should also be used when drawing circle, rectangle, line, ray... to know how to center the outline.

I made a texture pipe.png at D:\Me\Dev\Progra\Rust\Hexga\Hexga\_tmp\pipe.png
It's a 3 image, left, middle, right, rectangle of 32x32 each that make a pipe. 
Make an exemple with it and a cuve, where the pipe is draw into the curve.








For stuff like circle/ellipse/curve, the precision should be generic I guess.
I should be possible to use some integer like in

/// `R` is the radius (see [`EllipseRadius`]): a vector for an ellipse, the same for both axes for a [`DrawCircle`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DrawEllipse<F: Float = float, R = Vector2<F>> {
    /// The center and the radius.
    pub ellipse: Tickness<Vector2<F>, R>,
    /// The number of triangles. At least 3.
    pub segments: usize, // Todo: a policy depending on the radius / the size on the screen ?
}


but it should also be possible to give
- let the engine decide ? let the component decide a raisonable way ?
(depending on how much free budget was remaning for the last frame, to use the max frame budget - 20%)






Note for:

 an coef (0 = center, 1 = on top, -1 inside the curve). This coef should also be used when drawing circle, rectangle, line, ray... to know how to center the outline.

the current DrawCircle/DrawRect etc... should not change, but it should be a generic wrapper over them for outline (outline radius + outline center) (shoudl also work with Tickness (by default, tickness of 0 = center = same beahvior as Tickness). Make some shape /line/ray and curve examples about it