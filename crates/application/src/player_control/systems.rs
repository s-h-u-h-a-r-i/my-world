use bevy_ecs::prelude::*;
use simulation::MovementIntent;

use super::{PlayedCharacter, PlayerMovementRequested};

pub(super) fn route_player_movement(
    mut requests: MessageReader<PlayerMovementRequested>,
    played: Option<Res<PlayedCharacter>>,
    mut characters: Query<&mut MovementIntent>,
) {
    let Some(request) = requests.read().last().copied() else {
        return;
    };

    let Some(played) = played else {
        return;
    };

    let Ok(mut intent) = characters.get_mut(played.0) else {
        return;
    };

    *intent = request.0;
}
