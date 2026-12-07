//! Entities (a rectangle and a value) with an id, and quick queries of the ones in a rectangle:
//! [`SpatialRectOf`], and [`SpatialOf`] for entities that move often.
use super::*;

mod entity;
pub use entity::*;

mod entities;
pub use entities::*;

mod spatial_rect;
pub use spatial_rect::*;

mod spatial;
pub use spatial::*;

mod world;
pub use world::*;

pub mod acceleration;
pub use acceleration::*;

pub mod prelude {
    pub use super::entities::SpatialEntitiesOf;
    pub use super::entity::{SpatialEntity, SpatialEntityRect};
    pub use super::world::SpatialWorld;
    pub use super::spatial::{
        Spatial, Spatial1, Spatial1Of, Spatial1i, Spatial2, Spatial2Of, Spatial2i, Spatial3, Spatial3Of, Spatial3i, Spatial4, Spatial4Of, Spatial4i, SpatialID,
        SpatialInt, SpatialOf,
    };
    pub use super::spatial_rect::{
        SpatialRect, SpatialRect1, SpatialRect1i, SpatialRect2, SpatialRect2i, SpatialRect3, SpatialRect3i, SpatialRect4, SpatialRect4i, SpatialRectID,
        SpatialRectInt, SpatialRectOf,
    };
}

pub mod traits {
    pub use super::entity::ISpatialEntity;
    pub use super::acceleration::SpatialAcceleration;
    pub use super::world::SpatialPolicy;
}

#[cfg(test)]
mod tests;
