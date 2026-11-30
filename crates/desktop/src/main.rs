use application::ApplicationPlugin;
use bevy::prelude::*;
use simulation::SimulationPlugin;

fn main() {
    App::new()
        .add_plugins((
            DefaultPlugins.set(WindowPlugin {
                primary_window: Some(Window {
                    title: "My World".into(),
                    ..default()
                }),
                ..default()
            }),
            SimulationPlugin,
            ApplicationPlugin,
        ))
        .run();
}
