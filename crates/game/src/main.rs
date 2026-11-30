mod presentation;

use bevy::prelude::*;
use simulation::SimulationPlugin;

use presentation::PresentationPlugin;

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
            PresentationPlugin,
        ))
        .run();
}
