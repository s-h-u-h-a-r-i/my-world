mod components;
mod facing;
mod movement;
mod settings;

pub use components::{Character, CharacterBody, Motion};
pub(crate) use facing::FacingPlugin;
pub use facing::{BodyFacing, BodyTurning, LookIntent};
pub(crate) use movement::movement_force;
pub use movement::{MovementIntent, MovementSpeed};
