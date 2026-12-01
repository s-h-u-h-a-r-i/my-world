mod components;
mod settings;
mod systems;

#[cfg(test)]
mod tests;

use bevy::prelude::*;

pub(super) struct PlayerCameraPlugin;

impl Plugin for PlayerCameraPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, systems::spawn_player_camera)
            .add_systems(Update, systems::update_player_camera_transform);
    }
}
