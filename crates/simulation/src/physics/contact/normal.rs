use std::{error::Error, fmt};

use glam::DVec3;

/// A dimensionless unit normal pointing from the second collider toward the first.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ContactNormal(DVec3);

impl ContactNormal {
    pub fn new(toward_first: DVec3) -> Result<Self, InvalidContactNormal> {
        if !toward_first.is_finite() {
            return Err(InvalidContactNormal);
        }
        let largest_component = toward_first.abs().max_element();
        if largest_component == 0.0 {
            return Err(InvalidContactNormal);
        }

        // Scaling first keeps the squared length in [1, 3], even at extreme magnitudes.
        Ok(Self((toward_first / largest_component).normalize()))
    }

    pub const fn toward_first(self) -> DVec3 {
        self.0
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InvalidContactNormal;

impl fmt::Display for InvalidContactNormal {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("contact normal must be finite and nonzero")
    }
}

impl Error for InvalidContactNormal {}
