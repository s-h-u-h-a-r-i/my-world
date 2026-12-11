use std::{error::Error, fmt};

use glam::DVec3;

use super::ConvexGeometry;
use crate::physics::Orientation;

/// Geometry attached at a fixed offset and orientation from a translating body.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Collider {
    geometry: ConvexGeometry,
    offset_metres: DVec3,
    orientation: Orientation,
}

impl Collider {
    pub const fn new(geometry: ConvexGeometry) -> Self {
        Self {
            geometry,
            offset_metres: DVec3::ZERO,
            orientation: Orientation::IDENTITY,
        }
    }

    /// Sets the fixed pose relative to the body's reference point.
    pub fn with_local_pose(
        self,
        offset_metres: DVec3,
        orientation: Orientation,
    ) -> Result<Self, InvalidColliderPose> {
        if !offset_metres.is_finite() {
            return Err(InvalidColliderPose);
        }
        Ok(Self {
            offset_metres,
            orientation,
            ..self
        })
    }

    pub(super) const fn geometry(&self) -> ConvexGeometry {
        self.geometry
    }

    pub(super) const fn offset_metres(&self) -> DVec3 {
        self.offset_metres
    }

    pub(super) const fn orientation(&self) -> Orientation {
        self.orientation
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InvalidColliderPose;

impl fmt::Display for InvalidColliderPose {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("a collider pose requires a finite offset")
    }
}

impl Error for InvalidColliderPose {}
