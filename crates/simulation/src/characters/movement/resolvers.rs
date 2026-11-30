use bevy_ecs::prelude::Entity;
use bevy_math::DVec3;

use super::MovementResolver;
use crate::WorldPosition;

pub(super) struct UnrestrictedMovement;

impl MovementResolver for UnrestrictedMovement {
    fn resolve(
        &self,
        _character: Entity,
        _position: WorldPosition,
        requested_displacement: DVec3,
    ) -> DVec3 {
        requested_displacement
    }
}
