use std::{error::Error, fmt};

use glam::DVec3;
use world::celestial::SphericalBody;

use crate::physics::{Acceleration, InvalidAcceleration, vector::euclidean_length};

/// Returns Newtonian acceleration in m/s² at a point on or outside the sphere.
/// Both positions are in metres in the same coordinate frame. The source is
/// spherically symmetric; by the [shell theorem](https://openstax.org/books/university-physics-volume-1/pages/13-1-newtons-law-of-universal-gravitation),
/// exterior gravity is that of a point mass at its centre.
///
/// An interior point is rejected because the domain depends on this body's radius
/// and its distance from the query point, not on either coordinate alone.
pub fn acceleration_at(
    body: &SphericalBody,
    centre_metres: DVec3,
    position_metres: DVec3,
) -> Result<Acceleration, GravityError> {
    if !centre_metres.is_finite() || !position_metres.is_finite() {
        return Err(GravityError::NonFiniteCoordinates);
    }

    let toward_centre = centre_metres - position_metres;
    let distance_metres = euclidean_length(toward_centre);
    if !distance_metres.is_finite() {
        return Err(GravityError::OutOfRange);
    }
    if distance_metres < body.radius_metres() {
        return Err(GravityError::InsideBody);
    }

    let inward_direction = toward_centre / distance_metres;
    let magnitude = body.gravitational_parameter() / distance_metres / distance_metres;
    Acceleration::new(inward_direction * magnitude).map_err(GravityError::InvalidAcceleration)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GravityError {
    NonFiniteCoordinates,
    InsideBody,
    OutOfRange,
    InvalidAcceleration(InvalidAcceleration),
}

impl fmt::Display for GravityError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NonFiniteCoordinates => {
                formatter.write_str("the centre and query position must be finite")
            }
            Self::InsideBody => {
                formatter.write_str("exterior gravity requires a point on or outside the surface")
            }
            Self::OutOfRange => formatter.write_str("distance exceeds the numeric range"),
            Self::InvalidAcceleration(error) => write!(
                formatter,
                "could not calculate exterior gravitational acceleration: {error}"
            ),
        }
    }
}

impl Error for GravityError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::InvalidAcceleration(error) => Some(error),
            _ => None,
        }
    }
}
