use super::facing::{BodyFacing, BodyTurning, LookIntent};
use super::settings::*;
use bevy_ecs::prelude::Component;
use bevy_math::DVec3;

#[derive(Component, Debug)]
#[require(BodyFacing, BodyTurning, LookIntent, CharacterBody, Motion)]
pub struct Character;

#[derive(Component, Debug, Clone, Copy)]
pub struct CharacterBody {
    pub(crate) mass_kilograms: f32,
    pub(crate) height_metres: f32,
    pub(crate) radius_metres: f32,
}

impl CharacterBody {
    pub fn new(mass_kilograms: f32, height_metres: f32, radius_metres: f32) -> Self {
        assert!(mass_kilograms.is_finite() && mass_kilograms > 0.0);
        assert!(radius_metres.is_finite() && radius_metres > 0.0);
        assert!(height_metres.is_finite() && height_metres > 2.0 * radius_metres);

        Self {
            mass_kilograms,
            height_metres,
            radius_metres,
        }
    }

    pub fn height_metres(self) -> f32 {
        self.height_metres
    }

    pub fn radius_metres(self) -> f32 {
        self.radius_metres
    }

    pub fn mass_kilograms(self) -> f32 {
        self.mass_kilograms
    }
}

impl Default for CharacterBody {
    fn default() -> Self {
        Self::new(BODY_MASS_KILOGRAMS, BODY_HEIGHT_METRES, BODY_RADIUS_METRES)
    }
}

#[derive(Component, Debug, Clone, Copy, Default)]
pub struct Motion {
    pub(crate) velocity_metres_per_second: DVec3,
}

impl Motion {
    pub fn velocity_metres_per_second(self) -> DVec3 {
        self.velocity_metres_per_second
    }
}
