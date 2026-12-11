use std::{error::Error, fmt};

use glam::DVec3;

use super::{
    Collider, ColliderSweep, ImpactError, Restitution, SweepContact, SweepError, first_contact,
    resolve_normal_impact,
};
use crate::physics::{
    Acceleration, StepInterval,
    rigid_bodies::{LinearMotion, MotionError, RigidBodyState},
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PairStep {
    pub first: RigidBodyState,
    pub second: RigidBodyState,
    pub contact: Option<SweepContact>,
}

/// Advances two translating bodies with at most one normal impact.
/// Motion is force-free and collider orientations are fixed throughout the interval.
pub fn advance_pair(
    first: RigidBodyState,
    first_collider: &Collider,
    second: RigidBodyState,
    second_collider: &Collider,
    restitution: Restitution,
    elapsed: StepInterval,
) -> Result<PairStep, PairStepError> {
    let first_end = first
        .motion()
        .advance_with_constant_acceleration(Acceleration::ZERO, elapsed)?;
    let second_end = second
        .motion()
        .advance_with_constant_acceleration(Acceleration::ZERO, elapsed)?;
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

    let (before_impact, after_impact) = contact.split_interval(elapsed);
    // Velocities before contact equal the initial velocities in a force-free step.
    let response = resolve_normal_impact(&first, &second, contact.normal(), restitution)?;

    Ok(PairStep {
        first: advance_through_impact(
            first,
            response.first_velocity_metres_per_second,
            before_impact,
            after_impact,
        )?,
        second: advance_through_impact(
            second,
            response.second_velocity_metres_per_second,
            before_impact,
            after_impact,
        )?,
        contact: Some(contact),
    })
}

fn advance_through_impact(
    body: RigidBodyState,
    velocity_metres_per_second: DVec3,
    before_impact: StepInterval,
    after_impact: StepInterval,
) -> Result<RigidBodyState, MotionError> {
    let at_contact = body
        .motion()
        .advance_with_constant_acceleration(Acceleration::ZERO, before_impact)?;
    let rebound = LinearMotion::new(at_contact.position_metres(), velocity_metres_per_second)?;
    let end = rebound.advance_with_constant_acceleration(Acceleration::ZERO, after_impact)?;
    Ok(body.with_motion(end))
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
