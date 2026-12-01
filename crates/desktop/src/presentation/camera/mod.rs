mod commands;
mod components;
mod settings;
mod systems;

#[cfg(test)]
mod tests;

pub(crate) use commands::CameraLookRequested;

use bevy::prelude::*;

pub(super) struct PlayerCameraPlugin;

impl Plugin for PlayerCameraPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<CameraLookRequested>()
            .add_systems(Startup, systems::spawn_player_camera)
            .add_systems(
                Update,
                (
                    systems::apply_look_requests,
                    systems::update_player_camera_transform,
                )
                    .chain(),
            );
    }
}
