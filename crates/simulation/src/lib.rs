mod foundation;
mod gameplay;

pub use foundation::GroundPosition;
pub use gameplay::Locomotion;

use bevy_app::{App, Plugin};
use bevy_time::{Fixed, Time};

pub struct SimulationPlugin;

impl Plugin for SimulationPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Time::<Fixed>::from_hz(20.0))
            .add_plugins(gameplay::LocomotionPlugin);
    }
}
