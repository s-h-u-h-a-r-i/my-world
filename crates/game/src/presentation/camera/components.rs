//! State owned by the camera feature.

use bevy::prelude::*;
use std::collections::VecDeque;

#[derive(Component)]
#[require(RotationInertia)]
pub(in crate::presentation) struct OrbitCamera {
    pub(super) focus: Vec3,
    pub(super) yaw_radians: f32,
    pub(super) zoom: f32,
    pub(super) target_zoom: f32,
}

#[derive(Component, Default)]
pub(in crate::presentation) struct RotationInertia {
    pub(super) dragging: bool,
    // Each sample contains elapsed seconds and rotation in radians.
    pub(super) samples: VecDeque<(f32, f32)>,
    pub(super) sampled_seconds: f32,
    // Signed radians per second.
    pub(super) angular_velocity: f32,
}
