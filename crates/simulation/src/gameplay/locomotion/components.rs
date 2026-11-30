use bevy_ecs::prelude::Component;

use crate::GroundPosition;

#[derive(Component, Debug)]
pub struct Locomotion {
    pub(super) walking_speed: f32,
    pub(super) destination: Option<GroundPosition>,
}

impl Locomotion {
    pub fn new(walking_speed: f32) -> Self {
        assert!(
            walking_speed.is_finite() && walking_speed > 0.0,
            "walking speed must be finite and greater than zero"
        );

        Self {
            walking_speed,
            destination: None,
        }
    }

    pub fn request_destination(&mut self, destination: GroundPosition) {
        self.destination = Some(destination)
    }

    pub fn destination(&self) -> Option<GroundPosition> {
        self.destination
    }
}
