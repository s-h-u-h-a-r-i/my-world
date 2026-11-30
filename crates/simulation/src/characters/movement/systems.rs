use bevy_ecs::prelude::{Entity, Query, Res};
use bevy_time::{Fixed, Time};

use super::{MovementEnvironment, MovementIntent, MovementSpeed};
use crate::WorldPosition;

pub(super) fn move_characters(
    time: Res<Time<Fixed>>,
    environment: Res<MovementEnvironment>,
    mut characters: Query<(Entity, &mut WorldPosition, &MovementIntent, &MovementSpeed)>,
) {
    for (entity, mut position, intent, speed) in &mut characters {
        let requested_displacement =
            intent.direction() * speed.metres_per_second() * time.delta_secs_f64();
        let displacement = environment.resolve(entity, *position, requested_displacement);

        position.translate(displacement);
    }
}
