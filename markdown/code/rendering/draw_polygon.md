Drawer:

Builder (with default field/arg) + used to draw ?


Make an exemple about drawing polygon.
Drawing outline (very similar to curve)

How edge are handle. 
Sharp, Curve, Round... General policy + optional per vertex policy.


be generic over the container for storing the edge: Deref<[Vector<T,N>]> ???

+

Make some exemple to draw polygon, where the user can change the general policy
(sharp, curve, rounded), 

(left) clicking on a edge
- overide it's policy with the current policy, if the set policy was not set
- otherwise, change to next policy

(right) clicking on a edge remove it's policy (set to none)

the user should be able to change the current policy kind, and also change the current policy param using the ui (ex: with a slider change the Round)

I like the piple example.

make another new pipe example (keep the current pipe exaple unchanged), with more customisation. Per vertex policy. Possibility to influence the derivate at a given point (optional)


I guess Curve/Trajectory and Polygon should share the same api, maybe even the same data structure in common.

Make some exemple about displaying polygon outline,
filling polygon with a uniform color,
filling a polygon with one or multiple seamless textures (like rock.png) with different UV/scalling, and also having some repeating textures for the edge (similar to pipe)