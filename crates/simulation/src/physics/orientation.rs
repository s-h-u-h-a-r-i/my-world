use std::{error::Error, fmt};

use glam::DQuat;

/// A rotation from local axes into the enclosing coordinate frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Orientation(DQuat);

impl Orientation {
    pub const IDENTITY: Self = Self(DQuat::IDENTITY);

    pub fn new(rotation: DQuat) -> Result<Self, InvalidOrientation> {
        if !rotation.is_normalized() {
            return Err(InvalidOrientation);
        }
        Ok(Self(rotation.normalize()))
    }

    pub const fn quaternion(self) -> DQuat {
        self.0
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InvalidOrientation;

impl fmt::Display for InvalidOrientation {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("orientation must be a unit quaternion")
    }
}

impl Error for InvalidOrientation {}
