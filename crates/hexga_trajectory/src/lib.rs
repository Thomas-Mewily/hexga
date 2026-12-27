#![doc = include_str!("../README.md")]
#![allow(unused_imports)]

use hexga_core::prelude::*;
use hexga_math::prelude::*;
use hexga_math::*;
use std::sync::OnceLock;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

mod sample;
pub use sample::*;

mod laps;
pub use laps::*;

mod itrajectory;
pub use itrajectory::*;

mod interpolation;
pub use interpolation::*;

mod corner;
pub use corner::*;

mod points;
pub use points::*;

mod trajectory;
pub use trajectory::*;

mod shapes;
pub use shapes::*;

mod walk;
pub use walk::*;

mod network;
pub use network::*;

pub mod prelude {
    pub use super::traits::*;
    pub use super::{
        AxisOrder, EdgeId, Laps, NetworkCursor, NetworkDistances, NetworkPath, NetworkPos, NetworkWay, NodeId, RectLines, Reversed, Trajectory, TrajectoryCorner, TrajectoryCursor, TrajectoryInterpolation, TrajectoryNearest, TrajectoryNetwork, TrajectoryPoint,
        TrajectorySample, TrajectoryWalk,
    };
}

pub mod traits {
    pub use super::{ITrajectory, TrajectoryPoints};
}
