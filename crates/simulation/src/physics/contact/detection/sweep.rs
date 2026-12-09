use std::{error::Error, fmt};

use glam::DVec3;
use parry3d_f64::{
    math::Pose,
    query::{ShapeCastOptions, ShapeCastStatus, cast_shapes, contact},
    shape::Shape,
};

use super::SweepContact;
use crate::physics::contact::Collider;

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
        .geometry
        .scale_metres()
        .max(second.collider.geometry.scale_metres());
    let relative_start_metres = first.start_position_metres - second.start_position_metres;
    let relative_end_metres = first.end_position_metres - second.end_position_metres;
    let collider_offset_metres = first.collider.offset_metres - second.collider.offset_metres;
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
    let first_pose = Pose::from_parts(start, first.collider.orientation);
    let second_pose = Pose::from_parts(DVec3::ZERO, second.collider.orientation);
    first
        .collider
        .geometry
        .with_scaled_shape(scale, |first_shape| {
            second
                .collider
                .geometry
                .with_scaled_shape(scale, |second_shape| {
                    sweep_shapes(first_pose, travel, first_shape, second_pose, second_shape)
                })
                .ok_or(SweepError::OutOfRange)?
        })
        .ok_or(SweepError::OutOfRange)?
}

fn sweep_shapes(
    first_pose: Pose,
    travel: DVec3,
    first: &dyn Shape,
    second_pose: Pose,
    second: &dyn Shape,
) -> Result<Option<SweepContact>, SweepError> {
    if let Some(touch) = boundary_contact(&first_pose, first, &second_pose, second)? {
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
        &first_pose,
        travel,
        first,
        &second_pose,
        DVec3::ZERO,
        second,
        options,
    )
    .map_err(|_| SweepError::UnsupportedGeometry)?;
    if let Some(hit) = hit {
        match hit.status {
            ShapeCastStatus::Converged => {}
            ShapeCastStatus::PenetratingOrWithinTargetDist
            | ShapeCastStatus::Failed
            | ShapeCastStatus::OutOfIterations => return Err(SweepError::DidNotConverge),
        }
        return sweep_contact(hit.time_of_impact, second_pose.rotation * hit.normal2).map(Some);
    }

    // A hit exactly at the endpoint may round just beyond the cast's time limit.
    let end_pose = Pose::from_parts(first_pose.translation + travel, first_pose.rotation);
    if let Some(touch) = boundary_contact(&end_pose, first, &second_pose, second)? {
        if touch.dist.abs() <= NORMALIZED_TOUCH_TOLERANCE {
            return sweep_contact(1.0, touch.normal2).map(Some);
        }
        return Err(SweepError::DidNotConverge);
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
    .map_err(|_| SweepError::UnsupportedGeometry)
}

fn sweep_contact(fraction: f64, normal: DVec3) -> Result<SweepContact, SweepError> {
    let normal_toward_first = normal.try_normalize().ok_or(SweepError::DidNotConverge)?;
    if !(0.0..=1.0).contains(&fraction) {
        return Err(SweepError::DidNotConverge);
    }
    Ok(SweepContact {
        fraction,
        normal_toward_first,
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SweepError {
    NonFinitePosition,
    InitiallyOverlapping,
    OutOfRange,
    UnsupportedGeometry,
    DidNotConverge,
}

impl fmt::Display for SweepError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::NonFinitePosition => "sweep positions must have finite coordinates",
            Self::InitiallyOverlapping => "colliders overlap at the start of the step",
            Self::OutOfRange => "collider sweep exceeds the numeric range",
            Self::UnsupportedGeometry => "the collider geometry pair is unsupported",
            Self::DidNotConverge => "the collider sweep could not determine first contact",
        })
    }
}

impl Error for SweepError {}
