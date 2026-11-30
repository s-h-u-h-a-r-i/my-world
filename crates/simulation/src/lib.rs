mod foundation;
mod gameplay;

pub use foundation::GroundPosition;
pub use gameplay::Locomotion;

use bevy_app::{App, Plugin};
use bevy_time::{Fixed, Time};

const SIMULATION_FRQUENCY_HZ: f64 = 20.0;

pub struct SimulationPlugin;

impl Plugin for SimulationPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Time::<Fixed>::from_hz(SIMULATION_FRQUENCY_HZ))
            .add_plugins(gameplay::LocomotionPlugin);
    }
}
