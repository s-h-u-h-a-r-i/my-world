mod components;
mod settings;
mod systems;

use bevy::prelude::*;

pub(super) struct EnvironmentPlugin;

impl Plugin for EnvironmentPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(ClearColor(settings::BACKGROUND))
            .add_systems(Startup, systems::spawn_lighting)
            .add_systems(Update, systems::add_ground_visuals);
    }
}
