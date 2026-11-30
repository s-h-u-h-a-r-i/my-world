mod background;
mod camera;
mod ground;
mod lighting;

use bevy::prelude::*;

pub struct PresentationPlugin;

impl Plugin for PresentationPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(ClearColor(background::BACKGROUND))
            .add_systems(
                Startup,
                (
                    ground::spawn_ground,
                    lighting::spawn_lighting,
                    camera::spawn_camera,
                ),
            )
            .add_systems(
                Update,
                (camera::control_camera, camera::update_camera_transform).chain(),
            );
    }
}
