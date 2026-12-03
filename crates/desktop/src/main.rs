mod input;
mod presentation;

use application::{ApplicationPlugin, SessionPlugin};
use bevy::prelude::*;
use simulation::{PhysicsPlugin, SimulationPlugin};

use input::PlayerInputPlugin;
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
            PhysicsPlugin,
            ApplicationPlugin,
            SessionPlugin,
            PlayerInputPlugin,
            PresentationPlugin,
        ))
        .run();
}
