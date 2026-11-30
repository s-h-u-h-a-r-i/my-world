mod commands;
mod resources;
mod systems;

#[cfg(test)]
mod tests;

pub use commands::PlayerMovementRequested;
pub use resources::PlayedCharacter;

use bevy_app::{App, Plugin, PreUpdate};
use bevy_ecs::prelude::*;

#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ApplicationSystems {
    RoutePlayerCommands,
}

pub(crate) struct PlayerControlPlugin;

impl Plugin for PlayerControlPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<PlayerMovementRequested>().add_systems(
            PreUpdate,
            systems::route_player_movement.in_set(ApplicationSystems::RoutePlayerCommands),
        );
    }
}
