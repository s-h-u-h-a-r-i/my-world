mod components;
mod systems;

pub use components::Locomotion;

use bevy_app::{App, FixedUpdate, Plugin};

pub(crate) struct LocomotionPlugin;

impl Plugin for LocomotionPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(FixedUpdate, systems::walk_to_destination);
    }
}
