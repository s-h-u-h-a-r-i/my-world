use crate::{Position3, Vector3};

/// Advances velocity by a half step using the acceleration at either endpoint.
pub(crate) fn half_kick(velocity: Vector3, acceleration: Vector3, step: f64) -> Vector3 {
    velocity.plus(acceleration.scaled(step * 0.5))
}

/// Advances position using the velocity at the midpoint of the step.
pub(crate) fn drift(position: Position3, middle_velocity: Vector3, step: f64) -> Position3 {
    position.translated_by(middle_velocity.scaled(step))
}
