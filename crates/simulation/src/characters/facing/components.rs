use bevy_ecs::prelude::Component;
use bevy_math::DVec3;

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
