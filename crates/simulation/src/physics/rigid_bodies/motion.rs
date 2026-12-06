use std::{error::Error, fmt, time::Duration};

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

    pub fn advance_with_constant_acceleration(
        self,
        acceleration_metres_per_second_squared: DVec3,
        elapsed: Duration,
    ) -> Result<Self, MotionError> {
        if !acceleration_metres_per_second_squared.is_finite() {
            return Err(MotionError::NonFiniteInput);
        }

        let seconds = elapsed.as_secs_f64();
        let velocity_change = acceleration_metres_per_second_squared * seconds;
        let position_metres = self.position_metres
            + self.velocity_metres_per_second * seconds
            + velocity_change * (0.5 * seconds);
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
    OutOfRange,
}

impl fmt::Display for MotionError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::NonFiniteInput => "position, velocity, and acceleration must be finite",
            Self::OutOfRange => "the motion step produced and unrepresentable state",
        })
    }
}

impl Error for MotionError {}
