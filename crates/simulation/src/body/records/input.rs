use crate::{Position3, Vector3};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BodyInput {
    pub mass_kg: f64,
    pub position_m: Position3,
    pub velocity_mps: Vector3,
}

impl BodyInput {
    pub(crate) const fn is_valid(self) -> bool {
        self.mass_kg.is_finite()
            && self.mass_kg > 0.0
            && self.position_m.is_finite()
            && self.velocity_mps.is_finite()
    }
}
