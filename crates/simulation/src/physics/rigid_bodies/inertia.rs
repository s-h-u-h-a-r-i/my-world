use std::{error::Error, fmt};

use glam::DVec3;

/// The diagonal of the inertia tensor in the body's principal axes.
///
/// The moments are measured about the centre of mass in kg·m².
/// See [MIT's notes on the inertia tensor](https://ocw.mit.edu/courses/16-07-dynamics-fall-2009/dd277ec654440f4c2b5b07d6c286c3fd_MIT16_07F09_Lec26.pdf).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PrincipalInertia(DVec3);

impl PrincipalInertia {
    pub fn new(moments_kg_metres_squared: DVec3) -> Result<Self, InvalidPrincipalInertia> {
        if !moments_kg_metres_squared.is_finite() || moments_kg_metres_squared.min_element() <= 0.0
        {
            return Err(InvalidPrincipalInertia);
        }

        let mut moments = moments_kg_metres_squared.to_array();
        moments.sort_unstable_by(f64::total_cmp);
        let [smallest, middle, largest] = moments;
        if largest - middle > smallest {
            return Err(InvalidPrincipalInertia);
        }
        Ok(Self(moments_kg_metres_squared))
    }

    pub(super) fn angular_velocity(self, principal_axis_momentum: DVec3) -> DVec3 {
        principal_axis_momentum / self.0
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InvalidPrincipalInertia;

impl fmt::Display for InvalidPrincipalInertia {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(
            "principal moments must be positive, finite, and satisfy the triangle inequalities",
        )
    }
}

impl Error for InvalidPrincipalInertia {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_principal_moments() {
        assert!(PrincipalInertia::new(DVec3::new(1.0, 2.0, 3.0)).is_ok());
        for moments in [
            DVec3::ZERO,
            DVec3::new(1.0, -1.0, 1.0),
            DVec3::new(1.0, 1.0, 3.0),
            DVec3::splat(f64::INFINITY),
        ] {
            assert_eq!(PrincipalInertia::new(moments), Err(InvalidPrincipalInertia));
        }
    }
}
