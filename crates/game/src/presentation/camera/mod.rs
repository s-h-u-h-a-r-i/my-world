//! Camera feature registration.

mod components;
mod settings;
mod systems;

#[cfg(test)]
mod tests;

use bevy::prelude::*;

pub(super) struct CameraPlugin;

impl Plugin for CameraPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, systems::spawn_camera).add_systems(
            Update,
            (systems::control_camera, systems::update_camera_transform).chain(),
        );
    }
}
