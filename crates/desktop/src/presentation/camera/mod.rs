mod commands;
mod components;
mod settings;
mod systems;

#[cfg(test)]
mod tests;

pub(crate) use commands::CameraLookRequested;
pub(crate) use components::PlayerCamera;

use application::{ApplicationSystems, PlayerLookRequested};
use bevy::prelude::*;

#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum PlayerCameraSystems {
    ApplyLook,
}

pub(super) struct PlayerCameraPlugin;

impl Plugin for PlayerCameraPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<CameraLookRequested>()
            .add_message::<PlayerLookRequested>()
            .add_systems(Startup, systems::spawn_player_camera)
            .add_systems(
                PreUpdate,
                systems::apply_look_requests
                    .in_set(PlayerCameraSystems::ApplyLook)
                    .before(ApplicationSystems::RoutePlayerCommands),
            )
            .add_systems(Update, systems::update_player_camera_transform);
    }
}
