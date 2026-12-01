mod components;
mod movement;

pub use components::Character;
pub(crate) use movement::MovementPlugin;
pub use movement::{MovementEnvironment, MovementIntent, MovementResolver, MovementSpeed};
