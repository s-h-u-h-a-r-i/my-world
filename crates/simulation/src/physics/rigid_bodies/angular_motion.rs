use std::{error::Error, fmt};

use glam::{DQuat, DVec3};

use super::PrincipalInertia;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AngularMotion {
    inertia: PrincipalInertia,
    orientation: DQuat,
    angular_momentum: DVec3,
}

impl AngularMotion {
    /// The unit quaternion maps body principal axes into world axes.
    /// Angular momentum is a world-space vector in kg·m²/s.
    pub fn new(
        inertia: PrincipalInertia,
        orientation: DQuat,
        angular_momentum_kg_metres_squared_per_second: DVec3,
    ) -> Result<Self, AngularMotionError> {
        if !orientation.is_normalized() {
            return Err(AngularMotionError::InvalidOrientation);
        }
        Self {
            inertia,
            orientation: orientation.normalize(),
            angular_momentum: DVec3::ZERO,
        }
        .with_angular_momentum(angular_momentum_kg_metres_squared_per_second)
    }

    pub fn orientation(&self) -> DQuat {
        self.orientation
    }

    pub fn angular_momentum_kg_metres_squared_per_second(&self) -> DVec3 {
        self.angular_momentum
    }

    /// Converts momentum to velocity using the principal moments in body space.
    /// Returns the world-space angular velocity in rad/s.
    pub fn angular_velocity_radians_per_second(&self) -> DVec3 {
        let principal_axis_momentum = self.orientation.conjugate() * self.angular_momentum;
        self.orientation * self.inertia.angular_velocity(principal_axis_momentum)
    }

    pub(super) fn with_angular_momentum(
        self,
        angular_momentum: DVec3,
    ) -> Result<Self, AngularMotionError> {
        if !angular_momentum.is_finite() {
            return Err(AngularMotionError::NonFiniteMomentum);
        }
        let next = Self {
            angular_momentum,
            ..self
        };
        if !next.angular_velocity_radians_per_second().is_finite() {
            return Err(AngularMotionError::OutOfRange);
        }
        Ok(next)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AngularMotionError {
    InvalidOrientation,
    NonFiniteMomentum,
    OutOfRange,
}

impl fmt::Display for AngularMotionError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::InvalidOrientation => "body orientation must be a unit quaternion",
            Self::NonFiniteMomentum => "angular momentum must be finite",
            Self::OutOfRange => "angular velocity is out of range",
        })
    }
}

impl Error for AngularMotionError {}
