mod components;
mod facing;
mod movement;

pub use components::Character;
pub(crate) use facing::FacingPlugin;
pub use facing::{BodyFacing, BodyTurning, LookIntent};
pub(crate) use movement::MovementPlugin;
pub use movement::{MovementEnvironment, MovementIntent, MovementResolver, MovementSpeed};
