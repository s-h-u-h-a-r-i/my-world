use std::{error::Error, fmt};

use glam::DVec3;
use parry3d_f64::{
    math::Pose,
    query::{ShapeCastOptions, ShapeCastStatus, Unsupported, cast_shapes, contact},
    shape::{Ball, Cuboid, Shape},
};

use super::SweepContact;
use crate::physics::{
    contact::{Collider, ContactNormal, InvalidContactNormal, geometry::ShapeDimensions},
    rigid_bodies::LinearMotion,
    step_interval::StepFraction,
};

// Signed distances within this fraction of the larger shape dimension are treated as touch.
const NORMALIZED_TOUCH_TOLERANCE: f64 = 1e-12;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ColliderSweep<'a> {
    collider: &'a Collider,
    start_position_metres: DVec3,
    end_position_metres: DVec3,
}

impl<'a> ColliderSweep<'a> {
    /// Positions describe the body's reference point in metres.
    pub fn new(
        collider: &'a Collider,
        start_position_metres: DVec3,
        end_position_metres: DVec3,
    ) -> Result<Self, SweepError> {
        if !start_position_metres.is_finite() || !end_position_metres.is_finite() {
            return Err(SweepError::NonFinitePosition);
        }
        Ok(Self {
            collider,
            start_position_metres,
            end_position_metres,
        })
    }

    pub(in crate::physics::contact) fn from_motion(
        collider: &'a Collider,
        start: LinearMotion,
        end: LinearMotion,
    ) -> Self {
        Self {
            collider,
            start_position_metres: start.position_metres(),
            end_position_metres: end.position_metres(),
        }
    }
}

/// Finds the first contact between two linearly translating colliders.
///
/// Time is returned as a fraction of the supplied paths. Initial touch is
/// reported at zero, and initial penetration beyond the numerical tolerance
/// is an error. Both collider orientations stay fixed.
/// [Parry's shape cast](https://docs.rs/parry3d-f64/0.31.1/parry3d_f64/query/fn.cast_shapes.html)
pub fn first_contact(
    first: &ColliderSweep<'_>,
    second: &ColliderSweep<'_>,
) -> Result<Option<SweepContact>, SweepError> {
    let scale = first
        .collider
        .geometry()
        .scale_metres()
        .max(second.collider.geometry().scale_metres());
    let relative_start_metres = first.start_position_metres - second.start_position_metres;
    let relative_end_metres = first.end_position_metres - second.end_position_metres;
    let collider_offset_metres = first.collider.offset_metres() - second.collider.offset_metres();
    let start = (relative_start_metres + collider_offset_metres) / scale;
    let end = (relative_end_metres + collider_offset_metres) / scale;
    let travel = (relative_end_metres - relative_start_metres) / scale;
    if !start.length_squared().is_finite()
        || !end.length_squared().is_finite()
        || !travel.length_squared().is_finite()
    {
        return Err(SweepError::OutOfRange);
    }

    // Keep the second shape stationary in a frame with world-aligned axes.
    let rotation = first.collider.orientation().quaternion();
    let start_pose = Pose::from_parts(start, rotation);
    let end_pose = Pose::from_parts(end, rotation);
    let second_pose = Pose::from_parts(DVec3::ZERO, second.collider.orientation().quaternion());
    with_scaled_shape(
        first.collider.geometry().dimensions(),
        scale,
        |first_shape| {
            with_scaled_shape(
                second.collider.geometry().dimensions(),
                scale,
                |second_shape| {
                    sweep_shapes(
                        start_pose,
                        end_pose,
                        travel,
                        first_shape,
                        second_pose,
                        second_shape,
                    )
                },
            )
        },
    )
}

fn with_scaled_shape<T>(
    dimensions: ShapeDimensions,
    scale_metres: f64,
    query: impl FnOnce(&dyn Shape) -> Result<T, SweepError>,
) -> Result<T, SweepError> {
    match dimensions {
        ShapeDimensions::Sphere { radius_metres } => {
            let radius = radius_metres / scale_metres;
            if radius == 0.0 {
                return Err(SweepError::OutOfRange);
            }
            query(&Ball::new(radius))
        }
        ShapeDimensions::Cuboid {
            half_extents_metres,
        } => {
            let half_extents = half_extents_metres / scale_metres;
            if half_extents.min_element() == 0.0 {
                return Err(SweepError::OutOfRange);
            }
            query(&Cuboid::new(half_extents))
        }
    }
}

fn sweep_shapes(
    start_pose: Pose,
    end_pose: Pose,
    travel: DVec3,
    first: &dyn Shape,
    second_pose: Pose,
    second: &dyn Shape,
) -> Result<Option<SweepContact>, SweepError> {
    if let Some(touch) = boundary_contact(&start_pose, first, &second_pose, second)? {
        if touch.dist < -NORMALIZED_TOUCH_TOLERANCE {
            return Err(SweepError::InitiallyOverlapping);
        }
        return sweep_contact(0.0, touch.normal2).map(Some);
    }
    if travel == DVec3::ZERO {
        return Ok(None);
    }

    let options = ShapeCastOptions::with_max_time_of_impact(1.0);
    let hit = cast_shapes(
        &start_pose,
        travel,
        first,
        &second_pose,
        DVec3::ZERO,
        second,
        options,
    )
    .map_err(|cause| SweepError::Backend(SweepBackendError(BackendFailure::ShapeCast(cause))))?;
    if let Some(hit) = hit {
        if hit.status != ShapeCastStatus::Converged {
            return Err(SweepError::Backend(SweepBackendError(
                BackendFailure::UnresolvedShapeCast(hit.status),
            )));
        }
        return sweep_contact(hit.time_of_impact, second_pose.rotation * hit.normal2).map(Some);
    }

    // A hit exactly at the endpoint may round just beyond the cast's time limit.
    // Query the supplied pose because reconstructing it from start + travel can lose precision.
    if let Some(touch) = boundary_contact(&end_pose, first, &second_pose, second)? {
        if touch.dist.abs() <= NORMALIZED_TOUCH_TOLERANCE {
            return sweep_contact(1.0, touch.normal2).map(Some);
        }
        return Err(SweepError::EndpointPenetration);
    }
    Ok(None)
}

fn boundary_contact(
    first_pose: &Pose,
    first: &dyn Shape,
    second_pose: &Pose,
    second: &dyn Shape,
) -> Result<Option<parry3d_f64::query::Contact>, SweepError> {
    // Unlike shape-cast normals, contact() returns world-space normals.
    contact(
        first_pose,
        first,
        second_pose,
        second,
        NORMALIZED_TOUCH_TOLERANCE,
    )
    .map_err(|cause| SweepError::Backend(SweepBackendError(BackendFailure::BoundaryContact(cause))))
}

fn sweep_contact(fraction: f64, normal: DVec3) -> Result<SweepContact, SweepError> {
    let fraction = StepFraction::new(fraction).ok_or(SweepError::InvalidContactFraction)?;
    let normal = ContactNormal::new(normal).map_err(SweepError::InvalidContactNormal)?;
    Ok(SweepContact::new(fraction, normal))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SweepError {
    NonFinitePosition,
    InitiallyOverlapping,
    OutOfRange,
    Backend(SweepBackendError),
    EndpointPenetration,
    InvalidContactFraction,
    InvalidContactNormal(InvalidContactNormal),
}

impl fmt::Display for SweepError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NonFinitePosition => {
                formatter.write_str("sweep positions must have finite coordinates")
            }
            Self::InitiallyOverlapping => {
                formatter.write_str("colliders overlap at the start of the step")
            }
            Self::OutOfRange => formatter.write_str("collider sweep exceeds the numeric range"),
            Self::Backend(error) => error.fmt(formatter),
            Self::EndpointPenetration => {
                formatter.write_str("colliders overlap at the end of a sweep that found no contact")
            }
            Self::InvalidContactFraction => {
                formatter.write_str("the sweep reported a contact time outside the step")
            }
            Self::InvalidContactNormal(error) => write!(
                formatter,
                "the sweep reported an invalid contact normal: {error}"
            ),
        }
    }
}

impl Error for SweepError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Backend(error) => Some(error),
            Self::InvalidContactNormal(error) => Some(error),
            _ => None,
        }
    }
}

/// A sweep query that the geometry backend could not complete.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SweepBackendError(BackendFailure);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BackendFailure {
    ShapeCast(Unsupported),
    BoundaryContact(Unsupported),
    UnresolvedShapeCast(ShapeCastStatus),
}

impl fmt::Display for SweepBackendError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.0 {
            BackendFailure::ShapeCast(error) => {
                write!(formatter, "could not cast the collider pair: {error}")
            }
            BackendFailure::BoundaryContact(error) => write!(
                formatter,
                "could not check collider contact at a step boundary: {error}"
            ),
            BackendFailure::UnresolvedShapeCast(status) => write!(
                formatter,
                "shape cast did not determine first contact ({status:?})"
            ),
        }
    }
}

impl Error for SweepBackendError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match &self.0 {
            BackendFailure::ShapeCast(error) | BackendFailure::BoundaryContact(error) => {
                Some(error)
            }
            BackendFailure::UnresolvedShapeCast(_) => None,
        }
    }
}
