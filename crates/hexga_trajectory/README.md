🚧 **Warning: Experimental Crate!** 🚧

This crate is currently in **beta** and **experimental**.
It is subject to **breaking changes** in future releases.
Use it at your own risk, and keep in mind that the API may change in future versions.


# hexga_trajectory

Trajectories, in any dimension, generic over the float.

- [`ITrajectory`]: anything that can be gone along: its length, the point and the direction at a distance (or a coef), the
  closest point to another one, where it jumps, how many laps. Everything is computed when it is asked: a circle, a segment,
  a rectangle, the lines of a text in a rectangle ([`RectLines`]) are trajectories without storing anything.
- [`Trajectory`]: points to reach, and how to go from one to the next ([`TrajectoryInterpolation`]: in a straight line, axis by
  axis, along a smooth spline...). A point can jump somewhere else once reached, and the trajectory can be closed, gone along
  several times, or forever ([`Laps`]).
  - Closed, it is a polygon ([`Trajectory::polygon`]). Its corners are sharp, round, curved or cut ([`TrajectoryCorner`]): the same
    for every point, or a different one for a point ([`TrajectoryPoint::corner`]).
  - A curve can be given its direction at a point ([`TrajectoryPoint::tangent`]).
  - Its points are in a `Vec`, or in any container, without copying them ([`Trajectory::over`], [`TrajectoryPoints`]).
- [`TrajectoryCursor`]: a place on a trajectory (given to each of its methods): to move along it, toward a point...
  [`TrajectoryWalk`] is the same with the trajectory, an `IteratorStep` (see `ping_pong` to go back and forth).
- [`TrajectoryNetwork`]: trajectories joined at their ends, branching at junctions. A [`NetworkCursor`] goes along it: at a
  junction, along the switch of the node for the edge it comes from, or toward a target by the shortest way
  ([`NetworkDistances`]). [`NetworkPath`] makes several of its edges one trajectory (to bend a texture across junctions...).

## Main Hexga crate

Check `hexga` : <https://crates.io/crates/hexga> if you are interested in a quick start, it regroup multiple hexga crates.
