use bevy_ecs::prelude::Component;
use bevy_math::DVec3;

#[derive(Component, Debug, Clone, Copy, Default, PartialEq)]
pub struct MovementIntent(DVec3);

impl MovementIntent {
    pub fn new(direction: DVec3) -> Self {
        assert!(direction.is_finite(), "movement intent must be finite");
        assert!(
            direction.length().is_finite(),
            "movement intent is too large"
        );

        Self(direction.clamp_length_max(1.0))
    }

    pub fn direction(self) -> DVec3 {
        self.0
    }
}

#[derive(Component, Debug, Clone, Copy)]
pub struct MovementSpeed(f64);

impl MovementSpeed {
    pub fn new(metres_per_second: f64) -> Self {
        assert!(
            metres_per_second.is_finite() && metres_per_second >= 0.0,
            "movement speed must be finite and non-negative"
        );

        Self(metres_per_second)
    }

    pub fn metres_per_second(self) -> f64 {
        self.0
    }
}
