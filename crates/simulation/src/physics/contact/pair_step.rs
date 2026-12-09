use std::{error::Error, fmt};

use glam::DVec3;

use super::{
    Collider, ColliderSweep, ImpactError, Restitution, SweepContact, SweepError, first_contact,
    resolve_normal_impact,
};
use crate::physics::rigid_bodies::{LinearMotion, MotionError, RigidBodyState};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PairStep {
    pub first: RigidBodyState,
    pub second: RigidBodyState,
    pub contact: Option<SweepContact>,
}

/// Advances two translating bodies for an interval in seconds with at most one
/// normal impact. Motion between impacts is force-free.
pub fn advance_pair(
    first: RigidBodyState,
    first_collider: &Collider,
    second: RigidBodyState,
    second_collider: &Collider,
    restitution: Restitution,
    elapsed_seconds: f64,
) -> Result<PairStep, PairStepError> {
    let first_end = first
        .motion()
        .advance_with_constant_acceleration(DVec3::ZERO, elapsed_seconds)?;
    let second_end = second
        .motion()
        .advance_with_constant_acceleration(DVec3::ZERO, elapsed_seconds)?;
    let first_sweep = ColliderSweep::new(
        first_collider,
        first.motion().position_metres(),
        first_end.position_metres(),
    )?;
    let second_sweep = ColliderSweep::new(
        second_collider,
        second.motion().position_metres(),
        second_end.position_metres(),
    )?;
    let Some(contact) = first_contact(&first_sweep, &second_sweep)? else {
        return Ok(PairStep {
            first: first.with_motion(first_end),
            second: second.with_motion(second_end),
            contact: None,
        });
    };

    let seconds_before_impact = elapsed_seconds * contact.fraction;
    let seconds_after_impact = elapsed_seconds - seconds_before_impact;
    let first_at_contact = first.with_motion(
        first
            .motion()
            .advance_with_constant_acceleration(DVec3::ZERO, seconds_before_impact)?,
    );

    let second_at_contact = second.with_motion(
        second
            .motion()
            .advance_with_constant_acceleration(DVec3::ZERO, seconds_before_impact)?,
    );
    let response = resolve_normal_impact(
        &first_at_contact,
        &second_at_contact,
        contact.normal_toward_first,
        restitution,
    )?;

    Ok(PairStep {
        first: advance_after_impact(
            first_at_contact,
            response.first_velocity_metres_per_second,
            seconds_after_impact,
        )?,
        second: advance_after_impact(
            second_at_contact,
            response.second_velocity_metres_per_second,
            seconds_after_impact,
        )?,
        contact: Some(contact),
    })
}

fn advance_after_impact(
    body: RigidBodyState,
    velocity_metres_per_second: DVec3,
    seconds: f64,
) -> Result<RigidBodyState, MotionError> {
    let motion = LinearMotion::new(body.motion().position_metres(), velocity_metres_per_second)?;
    Ok(body.with_motion(motion.advance_with_constant_acceleration(DVec3::ZERO, seconds)?))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PairStepError {
    Motion(MotionError),
    Sweep(SweepError),
    Impact(ImpactError),
}

impl fmt::Display for PairStepError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Motion(error) => error.fmt(formatter),
            Self::Sweep(error) => error.fmt(formatter),
            Self::Impact(error) => error.fmt(formatter),
        }
    }
}

impl Error for PairStepError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(match self {
            Self::Motion(error) => error,
            Self::Sweep(error) => error,
            Self::Impact(error) => error,
        })
    }
}

impl From<MotionError> for PairStepError {
    fn from(error: MotionError) -> Self {
        Self::Motion(error)
    }
}

impl From<SweepError> for PairStepError {
    fn from(error: SweepError) -> Self {
        Self::Sweep(error)
    }
}

impl From<ImpactError> for PairStepError {
    fn from(error: ImpactError) -> Self {
        Self::Impact(error)
    }
}
