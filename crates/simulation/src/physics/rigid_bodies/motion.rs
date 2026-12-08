use std::{error::Error, fmt};

use glam::DVec3;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LinearMotion {
    position_metres: DVec3,
    velocity_metres_per_second: DVec3,
}

impl LinearMotion {
    pub fn new(
        position_metres: DVec3,
        velocity_metres_per_second: DVec3,
    ) -> Result<Self, MotionError> {
        if !position_metres.is_finite() || !velocity_metres_per_second.is_finite() {
            return Err(MotionError::NonFiniteInput);
        }

        Ok(Self {
            position_metres,
            velocity_metres_per_second,
        })
    }

    pub fn position_metres(&self) -> DVec3 {
        self.position_metres
    }

    pub fn velocity_metres_per_second(&self) -> DVec3 {
        self.velocity_metres_per_second
    }

    /// Advances the state for an explicit interval in seconds with acceleration in m/s².
    pub fn advance_with_constant_acceleration(
        self,
        acceleration_metres_per_second_squared: DVec3,
        elapsed_seconds: f64,
    ) -> Result<Self, MotionError> {
        if !acceleration_metres_per_second_squared.is_finite() {
            return Err(MotionError::NonFiniteInput);
        }

        if !elapsed_seconds.is_finite() || elapsed_seconds < 0.0 {
            return Err(MotionError::InvalidElapsedTime);
        }

        let velocity_change = acceleration_metres_per_second_squared * elapsed_seconds;
        let position_metres = self.position_metres
            + self.velocity_metres_per_second * elapsed_seconds
            + velocity_change * (0.5 * elapsed_seconds);
        let velocity_metres_per_second = self.velocity_metres_per_second + velocity_change;

        if !position_metres.is_finite() || !velocity_metres_per_second.is_finite() {
            return Err(MotionError::OutOfRange);
        }
        Ok(Self {
            position_metres,
            velocity_metres_per_second,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MotionError {
    NonFiniteInput,
    InvalidElapsedTime,
    OutOfRange,
}

impl fmt::Display for MotionError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::NonFiniteInput => "position, velocity, and acceleration must be finite",
            Self::InvalidElapsedTime => "elapsed seconds must be finite and non-negative",
            Self::OutOfRange => "the motion step produced an unrepresentable state",
        })
    }
}

impl Error for MotionError {}
