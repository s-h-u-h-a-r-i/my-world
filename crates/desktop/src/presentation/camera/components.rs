use bevy::prelude::*;

use super::settings::{INITIAL_PITCH_DEGREES, INITIAL_YAW_DEGREES};

#[derive(Component)]
pub(crate) struct PlayerCamera {
    pub(super) yaw_radians: f32,
    pub(super) pitch_radians: f32,
}

impl Default for PlayerCamera {
    fn default() -> Self {
        Self {
            yaw_radians: INITIAL_YAW_DEGREES.to_radians(),
            pitch_radians: INITIAL_PITCH_DEGREES.to_radians(),
        }
    }
}

impl PlayerCamera {
    pub(crate) fn yaw_radians(&self) -> f32 {
        self.yaw_radians
    }
}
