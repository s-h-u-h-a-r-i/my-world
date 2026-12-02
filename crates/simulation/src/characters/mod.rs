mod components;
mod facing;
mod movement;

pub use components::Character;
pub use facing::BodyFacing;
pub(crate) use movement::MovementPlugin;
pub use movement::{MovementEnvironment, MovementIntent, MovementResolver, MovementSpeed};
