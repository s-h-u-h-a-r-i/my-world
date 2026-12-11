use std::{error::Error, fmt};

use glam::DVec3;

use super::{LinearMotion, RigidBodyState};

/// Applies an instantaneous impulse to a free, rigid body with angular state.
///
/// Both inputs are in world coordinates. The point is in metres and the
/// impulse in N·s. The body's pose is fixed during the impulse. The changes
/// in linear and angular momentum are J and r × J, where r is the offset
/// from the centre of mass to the point of application.
/// See [the impulse application derivation](https://web.stanford.edu/class/cs205b/lectures/lecture8.pdf#page=8).
pub fn apply_impulse_at_point(
    body: RigidBodyState,
    point_metres: DVec3,
    impulse_newton_seconds: DVec3,
) -> Result<RigidBodyState, ImpulseError> {
    if !point_metres.is_finite() || !impulse_newton_seconds.is_finite() {
        return Err(ImpulseError::NonFiniteInput);
    }
    let angular = body
        .angular_motion()
        .ok_or(ImpulseError::MissingAngularMotion)?;
    let motion = body.motion();
    let center_metres = motion.position_metres();
    let velocity_metres_per_second =
        motion.velocity_metres_per_second() + impulse_newton_seconds / body.mass_kg();
    let linear = LinearMotion::new(center_metres, velocity_metres_per_second)
        .map_err(|_| ImpulseError::OutOfRange)?;
    let offset_metres = point_metres - center_metres;
    let angular_momentum = angular.angular_momentum_kg_metres_squared_per_second()
        + offset_metres.cross(impulse_newton_seconds);
    let angular = angular
        .with_angular_momentum(angular_momentum)
        .map_err(|_| ImpulseError::OutOfRange)?;

    Ok(body.with_motion(linear).with_angular_motion(angular))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImpulseError {
    NonFiniteInput,
    MissingAngularMotion,
    OutOfRange,
}

impl fmt::Display for ImpulseError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::NonFiniteInput => "impulse and application point must be finite",
            Self::MissingAngularMotion => "impulse application requires angular motion",
            Self::OutOfRange => "impulse application produced an unrepresentable state",
        })
    }
}

impl Error for ImpulseError {}
