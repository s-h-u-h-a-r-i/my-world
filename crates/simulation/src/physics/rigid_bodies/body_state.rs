use std::{error::Error, fmt};

use crate::physics::rigid_bodies::AngularMotion;

use super::LinearMotion;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RigidBodyState {
    mass_kg: f64,
    motion: LinearMotion,
    angular_motion: Option<AngularMotion>,
}

impl RigidBodyState {
    pub fn new(mass_kg: f64, motion: LinearMotion) -> Result<Self, InvalidMass> {
        if !mass_kg.is_finite() || mass_kg <= 0.0 {
            return Err(InvalidMass);
        }
        Ok(Self {
            mass_kg,
            motion,
            angular_motion: None,
        })
    }

    pub fn mass_kg(&self) -> f64 {
        self.mass_kg
    }

    pub fn motion(&self) -> LinearMotion {
        self.motion
    }

    pub fn angular_motion(&self) -> Option<AngularMotion> {
        self.angular_motion
    }

    pub(in crate::physics) fn with_motion(self, motion: LinearMotion) -> Self {
        Self { motion, ..self }
    }

    pub fn with_angular_motion(self, angular_motion: AngularMotion) -> Self {
        Self {
            angular_motion: Some(angular_motion),
            ..self
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InvalidMass;

impl fmt::Display for InvalidMass {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("mass must be positive and finite")
    }
}

impl Error for InvalidMass {}

#[cfg(test)]
mod tests {
    use glam::DVec3;

    use super::{InvalidMass, LinearMotion, RigidBodyState};

    #[test]
    fn rejects_invalid_body_mass() {
        let motion = LinearMotion::new(DVec3::ZERO, DVec3::ZERO).unwrap();
        for mass in [0.0, -1.0, f64::NAN, f64::INFINITY] {
            assert_eq!(RigidBodyState::new(mass, motion), Err(InvalidMass));
        }
    }
}
