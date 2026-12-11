use std::{error::Error, fmt};

use glam::DVec3;

/// A finite acceleration vector in m/s².
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Acceleration(DVec3);

impl Acceleration {
    pub const ZERO: Self = Self(DVec3::ZERO);

    pub fn new(metres_per_second_squared: DVec3) -> Result<Self, InvalidAcceleration> {
        if !metres_per_second_squared.is_finite() {
            return Err(InvalidAcceleration);
        }
        Ok(Self(metres_per_second_squared))
    }

    pub const fn metres_per_second_squared(self) -> DVec3 {
        self.0
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InvalidAcceleration;

impl fmt::Display for InvalidAcceleration {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("acceleration must be finite")
    }
}

impl Error for InvalidAcceleration {}
