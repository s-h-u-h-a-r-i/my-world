use bevy_ecs::prelude::Component;
use bevy_math::DVec3;

use super::settings::{
    DEFAULT_COOMFORTABLE_LOOK_ANGLE_DEGREES, DEFAULT_TURN_RATE_DEGREES_PER_SECOND,
};

#[derive(Component, Debug, Clone, Copy, Default, PartialEq)]
pub struct BodyFacing {
    yaw_radians: f64,
}

impl BodyFacing {
    pub fn from_yaw_radians(yaw_radians: f64) -> Self {
        assert!(yaw_radians.is_finite(), "Body facing must be finite.");

        Self {
            yaw_radians: yaw_radians.rem_euclid(std::f64::consts::TAU),
        }
    }

    pub fn yaw_radians(self) -> f64 {
        self.yaw_radians
    }

    pub fn forward(self) -> DVec3 {
        let (sin, cos) = self.yaw_radians.sin_cos();
        DVec3::new(-sin, 0.0, -cos)
    }
}

#[derive(Component, Debug, Clone, Copy, Default, PartialEq)]
pub struct LookIntent {
    yaw_radians: Option<f64>,
}

impl LookIntent {
    pub fn from_yaw_radians(yaw_radians: f64) -> Self {
        assert!(yaw_radians.is_finite(), "Look intention must be finite.");

        Self {
            yaw_radians: Some(yaw_radians.rem_euclid(std::f64::consts::TAU)),
        }
    }

    pub fn yaw_radians(self) -> Option<f64> {
        self.yaw_radians
    }
}

#[derive(Component, Debug, Clone, Copy)]
pub struct BodyTurning {
    pub(super) comfortable_angle_radians: f64,
    pub(super) turn_rate_radians_per_second: f64,
}

impl BodyTurning {
    pub fn new(comfortable_angle_radians: f64, turn_rate_radians_per_second: f64) -> Self {
        assert!(
            comfortable_angle_radians.is_finite()
                && (0.0..std::f64::consts::PI).contains(&comfortable_angle_radians),
            "Comfortable look angle must be at least zero and less than pi radians."
        );
        assert!(
            turn_rate_radians_per_second.is_finite() && turn_rate_radians_per_second >= 0.0,
            "Body turn rate must be finite and non-negative."
        );

        Self {
            comfortable_angle_radians,
            turn_rate_radians_per_second,
        }
    }
}

impl Default for BodyTurning {
    fn default() -> Self {
        Self::new(
            DEFAULT_COOMFORTABLE_LOOK_ANGLE_DEGREES.to_radians(),
            DEFAULT_TURN_RATE_DEGREES_PER_SECOND.to_radians(),
        )
    }
}
