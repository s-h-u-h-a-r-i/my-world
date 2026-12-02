mod camera;
mod character;
mod environment;

pub(crate) use camera::{CameraLookRequested, PlayerCamera, PlayerCameraSystems};

use bevy::prelude::*;

pub(crate) struct PresentationPlugin;

impl Plugin for PresentationPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            environment::EnvironmentPlugin,
            character::CharacterPresentationPlugin,
            camera::PlayerCameraPlugin,
        ));
    }
}
