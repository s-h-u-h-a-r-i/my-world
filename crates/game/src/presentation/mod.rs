mod background;
mod camera;
mod ground;
mod lighting;

use bevy::prelude::*;

pub struct PresentationPlugin;

impl Plugin for PresentationPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(camera::CameraPlugin)
            .insert_resource(ClearColor(background::BACKGROUND))
            .add_systems(Startup, (ground::spawn_ground, lighting::spawn_lighting));
    }
}
