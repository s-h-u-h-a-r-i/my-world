use std::{error::Error, fmt};

use glam::DVec3;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SphereSweep {
    radius_metres: f64,
    start_centre_metres: DVec3,
    end_centre_metres: DVec3,
}

impl SphereSweep {
    pub fn new(
        radius_metres: f64,
        start_centre_metres: DVec3,
        end_centre_metres: DVec3,
    ) -> Result<Self, SphereSweepError> {
        if !radius_metres.is_finite() || radius_metres <= 0.0 {
            return Err(SphereSweepError::InvalidRadius);
        }
        if !start_centre_metres.is_finite() || !end_centre_metres.is_finite() {
            return Err(SphereSweepError::NonFiniteCentre);
        }

        Ok(Self {
            radius_metres,
            start_centre_metres,
            end_centre_metres,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SphereContact {
    pub fraction: f64,
    pub normal_toward_first: DVec3,
}

pub fn first_sphere_contact(
    first: &SphereSweep,
    second: &SphereSweep,
) -> Result<Option<SphereContact>, SphereSweepError> {
    // Work with the relative position of the two sphere centres.  Their
    // surfaces touch when this vector has length first.radius + second.radius.
    let start_offset = first.start_centre_metres - second.start_centre_metres;
    let end_offset = first.end_centre_metres - second.end_centre_metres;
    let combined_radius = first.radius_metres + second.radius_metres;

    if !start_offset.is_finite() || !end_offset.is_finite() || !combined_radius.is_finite() {
        return Err(SphereSweepError::OutOfRange);
    }

    // Scale the complete geometry before taking lengths or squares.  This
    // avoids overflow and underflow while preserving the result.
    let scale = combined_radius
        .max(start_offset.abs().max_element())
        .max(end_offset.abs().max_element());
    let start_offset = start_offset / scale;
    let end_offset = end_offset / scale;
    let combined_radius = combined_radius / scale;

    if combined_radius == 0.0 {
        return Err(SphereSweepError::OutOfRange);
    }

    let start_distance = robust_length(start_offset);
    if start_distance < combined_radius {
        return Err(SphereSweepError::InitiallyOverlapping);
    }
    if start_distance == combined_radius {
        return Ok(Some(SphereContact {
            fraction: 0.0,
            normal_toward_first: start_offset / start_distance,
        }));
    }

    let travel_offset = end_offset - start_offset;
    let travel_distance = robust_length(travel_offset);
    if travel_distance == 0.0 {
        return Ok(None);
    }

    // Express the sweep as a ray from start_offset in travel direction.
    // closest_distance_along_path is the signed distance of the ray's closest
    // approach point measured from the start.
    let travel_direction = travel_offset / travel_distance;
    let closest_distance_along_path = -start_offset.dot(travel_direction);
    if closest_distance_along_path <= 0.0 {
        return Ok(None);
    }

    // The cross product gives the perpendicular vector from the ray to the
    // origin.  Its length is the ray's closest miss distance.
    let perpendicular = start_offset.cross(travel_direction);
    let miss_distance = robust_length(perpendicular);
    if miss_distance > combined_radius {
        return Ok(None);
    }

    // For the first touch, compute the entry point on the ray and convert its
    // distance along the ray into a fraction of the sweep.
    let half_chord =
        (combined_radius - miss_distance).sqrt() * (combined_radius + miss_distance).sqrt();
    let entry_distance = (start_distance - combined_radius)
        * ((start_distance + combined_radius) / (closest_distance_along_path + half_chord));
    let fraction = entry_distance / travel_distance;

    if fraction > 1.0 && robust_length(end_offset) > combined_radius {
        return Ok(None);
    }

    // Recover the contact normal from the contact-centre offset.  This vector
    // points from the second sphere toward the first sphere.
    let contact_offset = travel_direction.cross(perpendicular) - travel_direction * half_chord;
    let contact_distance = robust_length(contact_offset);
    if contact_distance == 0.0 {
        return Err(SphereSweepError::OutOfRange);
    }

    Ok(Some(SphereContact {
        fraction: fraction.min(1.0),
        normal_toward_first: contact_offset / contact_distance,
    }))
}

fn robust_length(vector: DVec3) -> f64 {
    vector.x.hypot(vector.y).hypot(vector.z)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SphereSweepError {
    InvalidRadius,
    NonFiniteCentre,
    InitiallyOverlapping,
    OutOfRange,
}

impl fmt::Display for SphereSweepError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::InvalidRadius => "sphere radius must be positive and finite",
            Self::NonFiniteCentre => "sphere centres must have finite coordinates",
            Self::InitiallyOverlapping => "spheres overlap at the start of the step",
            Self::OutOfRange => "sphere sweep exceeds the numeric range",
        })
    }
}

impl Error for SphereSweepError {}
