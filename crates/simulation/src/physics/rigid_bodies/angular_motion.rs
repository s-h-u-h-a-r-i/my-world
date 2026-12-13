use std::{error::Error, fmt};

use glam::{DQuat, DVec3};

use super::PrincipalInertia;
use crate::physics::{InvalidOrientation, Orientation, StepInterval, vector::euclidean_length};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AngularMotion {
    inertia: PrincipalInertia,
    orientation: Orientation,
    angular_momentum: DVec3,
}

impl AngularMotion {
    /// The unit quaternion maps body principal axes into world axes.
    /// Angular momentum is a world-space vector in kg·m²/s.
    pub fn new(
        inertia: PrincipalInertia,
        orientation: Orientation,
        angular_momentum_kg_metres_squared_per_second: DVec3,
    ) -> Result<Self, AngularMotionError> {
        Self {
            inertia,
            orientation,
            angular_momentum: DVec3::ZERO,
        }
        .with_angular_momentum(angular_momentum_kg_metres_squared_per_second)
    }

    pub fn orientation(&self) -> Orientation {
        self.orientation
    }

    pub fn angular_momentum_kg_metres_squared_per_second(&self) -> DVec3 {
        self.angular_momentum
    }

    /// Converts momentum to velocity using the principal moments in body space.
    /// Returns the world-space angular velocity in rad/s.
    pub fn angular_velocity_radians_per_second(&self) -> DVec3 {
        let rotation = self.orientation.quaternion();
        let principal_axis_momentum = rotation.conjugate() * self.angular_momentum;
        rotation * self.inertia.angular_velocity(principal_axis_momentum)
    }

    /// Advances orientation over a torque-free interval with a midpoint step.
    ///
    /// World-space angular momentum is conserved. The midpoint estimates the
    /// changing angular velocity of a body with unequal principal moments.
    /// The caller chooses an interval short enough to resolve that change.
    /// See [MIT's notes on rigid-body dynamics](https://ocw.mit.edu/courses/8-09-classical-mechanics-iii-fall-2014/6fe39e8d5ce4ce746ca256dfea665eda_MIT8_09F14_Chapter_2.pdf#page=16).
    pub fn advance_torque_free(self, elapsed: StepInterval) -> Result<Self, AngularMotionError> {
        let seconds = elapsed.as_seconds();
        if seconds == 0.0 || self.angular_momentum == DVec3::ZERO {
            return Ok(self);
        }

        let midpoint =
            self.rotate_for(self.angular_velocity_radians_per_second(), seconds * 0.5)?;
        self.rotate_for(midpoint.angular_velocity_radians_per_second(), seconds)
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

    fn rotate_for(
        self,
        world_angular_velocity: DVec3,
        seconds: f64,
    ) -> Result<Self, AngularMotionError> {
        let angle_about_world_axis = world_angular_velocity * seconds;
        let angle_radians = euclidean_length(angle_about_world_axis);
        if !angle_radians.is_finite() {
            return Err(AngularMotionError::RotationOutOfRange);
        }
        if angle_radians == 0.0 {
            return Ok(self);
        }

        let world_axis = angle_about_world_axis / angle_radians;
        let delta = DQuat::from_axis_angle(world_axis, angle_radians);
        let orientation = Orientation::new(delta * self.orientation.quaternion())
            .map_err(AngularMotionError::InvalidStepOrientation)?;
        let next = Self {
            orientation,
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
    NonFiniteMomentum,
    OutOfRange,
    RotationOutOfRange,
    InvalidStepOrientation(InvalidOrientation),
}

impl fmt::Display for AngularMotionError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NonFiniteMomentum => formatter.write_str("angular momentum must be finite"),
            Self::OutOfRange => formatter.write_str("angular velocity is out of range"),
            Self::RotationOutOfRange => {
                formatter.write_str("the angular step angle is out of range")
            }
            Self::InvalidStepOrientation(error) => write!(
                formatter,
                "could not construct the orientation after rotation: {error}"
            ),
        }
    }
}

impl Error for AngularMotionError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::InvalidStepOrientation(error) => Some(error),
            _ => None,
        }
    }
}
