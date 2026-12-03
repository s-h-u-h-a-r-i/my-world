use super::settings::*;
use super::{MovementIntent, MovementSpeed};
use bevy_math::DVec3;

pub(crate) fn movement_force(
    intent: MovementIntent,
    speed: MovementSpeed,
    velocity: DVec3,
    mass_kilograms: f64,
    grounded: bool,
    seconds: f64,
) -> DVec3 {
    if !grounded || seconds <= 0.0 {
        return DVec3::ZERO;
    }

    let velocity = DVec3::new(velocity.x, 0.0, velocity.z);
    let direction = DVec3::new(intent.direction().x, 0.0, intent.direction().z);

    if direction == DVec3::ZERO {
        return DVec3::ZERO;
    }

    let opposing = direction.dot(velocity) < 0.0;
    let (target, maximum_force) = if opposing {
        (DVec3::ZERO, BRAKING_FORCE_NEWTONS)
    } else {
        (direction * speed.metres_per_second(), DRIVE_FORCE_NEWTONS)
    };

    let required_force = (target - velocity) * mass_kilograms / seconds;

    required_force.clamp_length_max(maximum_force)
    // TODO: is strength and stride also caterred for?
}
