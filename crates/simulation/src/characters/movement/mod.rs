mod components;
mod contracts;
mod resolvers;
mod resources;
mod systems;

#[cfg(test)]
mod tests;

pub use components::{MovementIntent, MovementSpeed};
pub use contracts::MovementResolver;
pub use resources::MovementEnvironment;

use bevy_app::{App, FixedUpdate, Plugin};

pub(crate) struct MovementPlugin;

impl Plugin for MovementPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<MovementEnvironment>()
            .add_systems(FixedUpdate, systems::move_characters);
    }
}
