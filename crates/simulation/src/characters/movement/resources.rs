use bevy_ecs::prelude::{Entity, Resource};
use bevy_math::DVec3;

use super::MovementResolver;
use super::resolvers::UnrestrictedMovement;
use crate::WorldPosition;

#[derive(Resource)]
pub struct MovementEnvironment {
    resolver: Box<dyn MovementResolver>,
}

impl MovementEnvironment {
    pub fn new(resolver: impl MovementResolver) -> Self {
        Self {
            resolver: Box::new(resolver),
        }
    }

    pub(super) fn resolve(
        &self,
        character: Entity,
        position: WorldPosition,
        requested_displacement: DVec3,
    ) -> DVec3 {
        let displacement = self
            .resolver
            .resolve(character, position, requested_displacement);

        assert!(
            displacement.is_finite(),
            "resolved displacement must be finite"
        );

        displacement
    }
}

impl Default for MovementEnvironment {
    fn default() -> Self {
        Self::new(UnrestrictedMovement)
    }
}
