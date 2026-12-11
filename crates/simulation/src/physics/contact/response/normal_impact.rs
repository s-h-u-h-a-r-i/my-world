use std::{error::Error, fmt};

use glam::DVec3;

use super::Restitution;
use crate::physics::{contact::ContactNormal, rigid_bodies::RigidBodyState};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ImpactResponse {
    pub impulse_on_first_newton_seconds: DVec3,
    pub first_velocity_metres_per_second: DVec3,
    pub second_velocity_metres_per_second: DVec3,
}

/// Resolves one instantaneous, frictionless impact in a translation-only model.
/// The normal points from the second body toward the first.
/// See [MIT's notes on impact](https://ocw.mit.edu/courses/16-07-dynamics-fall-2009/a867999737497c79fd8ffe97641c503f_MIT16_07F09_Lec09.pdf).
pub fn resolve_normal_impact(
    first: &RigidBodyState,
    second: &RigidBodyState,
    normal: ContactNormal,
    restitution: Restitution,
) -> Result<ImpactResponse, ImpactError> {
    let normal = normal.toward_first();
    let first_velocity = first.motion().velocity_metres_per_second();
    let second_velocity = second.motion().velocity_metres_per_second();
    let closing_speed = -(first_velocity - second_velocity).dot(normal);
    if !closing_speed.is_finite() {
        return Err(ImpactError::OutOfRange);
    }

    let first_mass = first.mass_kg();
    let second_mass = second.mass_kg();
    let lighter_mass = first_mass.min(second_mass);
    let heavier_mass = first_mass.max(second_mass);
    let reduced_mass = lighter_mass / (1.0 + lighter_mass / heavier_mass);
    let impulse_magnitude =
        (reduced_mass * closing_speed.max(0.0)) * (1.0 + restitution.coefficient());
    let impulse = normal * impulse_magnitude;
    let first_after = first_velocity + impulse / first_mass;
    let second_after = second_velocity - impulse / second_mass;

    if !impulse.is_finite() || !first_after.is_finite() || !second_after.is_finite() {
        return Err(ImpactError::OutOfRange);
    }

    Ok(ImpactResponse {
        impulse_on_first_newton_seconds: impulse,
        first_velocity_metres_per_second: first_after,
        second_velocity_metres_per_second: second_after,
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImpactError {
    OutOfRange,
}

impl fmt::Display for ImpactError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::OutOfRange => "the impact exceeds the numeric range",
        })
    }
}

impl Error for ImpactError {}
