use crate::{BodyInput, Position3, Vector3};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BodySample {
    pub mass_kg: f64,
    pub position_m: Position3,
    pub velocity_mps: Vector3,
    pub net_force_n: Vector3,
    pub acceleration_mps2: Vector3,
}

impl BodySample {
    pub(crate) const fn from_input(input: BodyInput) -> Self {
        Self {
            mass_kg: input.mass_kg,
            position_m: input.position_m,
            velocity_mps: input.velocity_mps,
            net_force_n: Vector3::ZERO,
            acceleration_mps2: Vector3::ZERO,
        }
    }
}
