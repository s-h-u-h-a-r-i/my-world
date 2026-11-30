mod presentation;

use bevy::prelude::*;
use simulation::SimulationPlugin;

use presentation::PresentationPlugin;

fn main() {
    App::new()
        .insert_resource(ClearColor(Color::srgb(0.08, 0.10, 0.14)))
        .add_plugins((
            DefaultPlugins.set(WindowPlugin {
                primary_window: Some(Window {
                    title: "My World".into(),
                    ..default()
                }),
                ..default()
            }),
            SimulationPlugin,
            PresentationPlugin,
        ))
        .run();
}
