use std::{error::Error, fmt};

use glam::{DQuat, DVec3};

use super::ConvexGeometry;

/// Geometry attached at a fixed offset and orientation from a translating body.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Collider {
    pub(super) geometry: ConvexGeometry,
    pub(super) offset_metres: DVec3,
    pub(super) orientation: DQuat,
}

impl Collider {
    pub const fn new(geometry: ConvexGeometry) -> Self {
        Self {
            geometry,
            offset_metres: DVec3::ZERO,
            orientation: DQuat::IDENTITY,
        }
    }

    /// Sets the fixed pose relative to the body's reference point.
    pub fn with_local_pose(
        self,
        offset_metres: DVec3,
        orientation: DQuat,
    ) -> Result<Self, InvalidColliderPose> {
        if !offset_metres.is_finite() || !orientation.is_normalized() {
            return Err(InvalidColliderPose);
        }
        Ok(Self {
            offset_metres,
            orientation: orientation.normalize(),
            ..self
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InvalidColliderPose;

impl fmt::Display for InvalidColliderPose {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("a collider pose requires a finite offset and a unit quaternion")
    }
}

impl Error for InvalidColliderPose {}
