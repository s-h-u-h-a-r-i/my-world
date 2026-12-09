use std::{error::Error, fmt};

/// A passive impact's dimensionless ratio of normal separation speed to normal approach speed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Restitution(f64);

impl Restitution {
    pub const NO_NORMAL_REBOUND: Self = Self(0.0);
    pub const PERFECTLY_ELASTIC: Self = Self(1.0);

    pub const fn new(coefficient: f64) -> Result<Self, InvalidRestitution> {
        if coefficient >= Self::NO_NORMAL_REBOUND.0 && coefficient <= Self::PERFECTLY_ELASTIC.0 {
            Ok(Self(coefficient))
        } else {
            Err(InvalidRestitution)
        }
    }

    pub(super) const fn coefficient(self) -> f64 {
        self.0
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InvalidRestitution;

impl fmt::Display for InvalidRestitution {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("restitution must be finite and between zero and one")
    }
}

impl Error for InvalidRestitution {}

#[cfg(test)]
mod tests {
    use super::{InvalidRestitution, Restitution};

    #[test]
    fn validates_the_passive_restitution_range() {
        assert_eq!(Restitution::new(0.0), Ok(Restitution::NO_NORMAL_REBOUND));
        assert_eq!(Restitution::new(1.0), Ok(Restitution::PERFECTLY_ELASTIC));
        for coefficient in [-0.1, 1.1, f64::NAN, f64::INFINITY] {
            assert_eq!(Restitution::new(coefficient), Err(InvalidRestitution));
        }
    }
}
