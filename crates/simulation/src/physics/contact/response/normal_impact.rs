use std::{error::Error, fmt};

use glam::DVec3;

use super::Restitution;
use crate::physics::{rigid_bodies::RigidBodyState, vector::euclidean_length};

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
    normal_toward_first: DVec3,
    restitution: Restitution,
) -> Result<ImpactResponse, ImpactError> {
    let normal_length = euclidean_length(normal_toward_first);
    if !normal_length.is_finite() || normal_length == 0.0 {
        return Err(ImpactError::InvalidNormal);
    }
    let normal = normal_toward_first / normal_length;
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
    InvalidNormal,
    OutOfRange,
}

impl fmt::Display for ImpactError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::InvalidNormal => "contact normal must be finite and nonzero",
            Self::OutOfRange => "the impact exceeds the numeric range",
        })
    }
}

impl Error for ImpactError {}
