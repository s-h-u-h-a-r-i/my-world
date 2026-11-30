use bevy_ecs::prelude::Entity;
use bevy_math::DVec3;

use crate::WorldPosition;

/// Resolves requested displacement against the current environment.
///
/// Inputs and output are world-space metres. The result must be finite.
/// Implementations may block or redirect motion, for example to slide along
/// a wall. The caller applies the returned displacement to authoritative state.
pub trait MovementResolver: Send + Sync + 'static {
    fn resolve(
        &self,
        character: Entity,
        position: WorldPosition,
        requested_displacement: DVec3,
    ) -> DVec3;
}
