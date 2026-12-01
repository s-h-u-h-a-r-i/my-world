use bevy::prelude::*;

#[derive(Message, Debug, Clone, Copy)]
pub(crate) struct CameraLookRequested {
    pub(super) yaw_delta_radians: f32,
    pub(super) pitch_delta_radians: f32,
}

impl CameraLookRequested {
    pub(crate) fn new(yaw_delta_radians: f32, pitch_delta_radians: f32) -> Self {
        assert!(yaw_delta_radians.is_finite() && pitch_delta_radians.is_finite());

        Self {
            yaw_delta_radians,
            pitch_delta_radians,
        }
    }
}
