mod characters;
mod world;

pub use bevy_math::DVec3;
pub use characters::{
    BodyFacing, BodyTurning, Character, LookIntent, MovementEnvironment, MovementIntent,
    MovementResolver, MovementSpeed,
};
pub use world::WorldPosition;

use bevy_app::{App, Plugin};
use bevy_time::{Fixed, Time};

const SIMULATION_TICKS_PER_SECOND: f64 = 60.0;

pub struct SimulationPlugin;

impl Plugin for SimulationPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Time::<Fixed>::from_hz(SIMULATION_TICKS_PER_SECOND))
            .add_plugins((characters::MovementPlugin, characters::FacingPlugin));
    }
}
