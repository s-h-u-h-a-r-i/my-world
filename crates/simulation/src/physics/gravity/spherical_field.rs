use std::{error::Error, fmt};

use glam::DVec3;
use world::celestial::SphericalBody;

use crate::physics::vector::euclidean_length;

/// Returns Newtonian acceleration in m/s² at a point on or outside the sphere.
/// Both positions are in metres in the same coordinate frame.
pub fn acceleration_at(
    body: &SphericalBody,
    centre_metres: DVec3,
    position_metres: DVec3,
) -> Result<DVec3, GravityError> {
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
    let acceleration = inward_direction * magnitude;
    if !acceleration.is_finite() {
        return Err(GravityError::OutOfRange);
    }

    Ok(acceleration)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GravityError {
    NonFiniteCoordinates,
    InsideBody,
    OutOfRange,
}

impl fmt::Display for GravityError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::NonFiniteCoordinates => "the centre and query position must be finite",
            Self::InsideBody => "exterior gravity requires a point on or outside the surface",
            Self::OutOfRange => "distance or acceleration exceeds the numeric range",
        })
    }
}

impl Error for GravityError {}
