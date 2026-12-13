use std::{error::Error, fmt};

use glam::DVec3;

use super::Restitution;
use crate::physics::{contact::ContactNormal, rigid_bodies::RigidBodyState};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ImpactResponse {
    /// The rounded impulse. At extreme scales a component can round to zero
    /// even when the corresponding velocity change is representable.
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
    let mass_ratio = lighter_mass / heavier_mass;
    let rebound_factor = (1.0 + restitution.coefficient()) / (1.0 + mass_ratio);
    let approach_speed = closing_speed.max(0.0);
    // Apply the dimensionless factor to the larger operand before multiplying
    // to keep a subnormal mass or speed from losing precision prematurely.
    let larger_operand = lighter_mass.max(approach_speed);
    let smaller_operand = lighter_mass.min(approach_speed);
    let scaled_larger_operand = larger_operand * rebound_factor;
    let impulse_magnitude = if scaled_larger_operand.is_finite() {
        smaller_operand * scaled_larger_operand
    } else {
        larger_operand * (smaller_operand * rebound_factor)
    };
    let impulse = normal * impulse_magnitude;

    let (first_change, second_change) = if impulse_magnitude < f64::MIN_POSITIVE {
        // Cancel mass analytically when the rounded impulse can lose precision.
        let normal_speed = normal * (approach_speed * rebound_factor);
        (
            normal_speed * (lighter_mass / first_mass),
            normal_speed * (lighter_mass / second_mass),
        )
    } else {
        (impulse / first_mass, impulse / second_mass)
    };
    let first_after = first_velocity + first_change;
    let second_after = second_velocity - second_change;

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
