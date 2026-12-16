//! Entities (a rectangle and a value) with an id, and quick queries of the ones in a rectangle:
//! [`SpatialOf`].
use super::*;

mod entity;
pub use entity::*;

mod entities;
pub use entities::*;

mod spatial;
pub use spatial::*;

mod world;
pub use world::*;

mod layer;
pub use layer::*;

pub mod acceleration;
pub use acceleration::*;

pub mod prelude {
    pub use super::entities::SpatialEntitiesOf;
    pub use super::entity::SpatialEntity;
    pub use super::layer::{SpatialIntFloatWorld, SpatialLayer, SpatialStack};
    pub use super::spatial::{
        Spatial, Spatial1, Spatial1Of, Spatial1i, Spatial2, Spatial2Of, Spatial2i, Spatial3, Spatial3Of, Spatial3i, Spatial4, Spatial4Of, Spatial4i, SpatialID,
        SpatialInt, SpatialOf,
    };
    pub use super::world::SpatialWorld;
}

pub mod traits {
    pub use super::acceleration::SpatialAcceleration;
    pub use super::world::SpatialPolicy;
}

#[cfg(test)]
mod tests;
