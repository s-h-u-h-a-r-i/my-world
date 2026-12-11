mod experiment;
mod view;

#[cfg(test)]
mod tests;

use bevy::prelude::*;

use crate::app::replay_requested;
use experiment::{Experiment, STEP_INTERVAL};

pub(crate) struct SphereCubeCollisionPlugin;

impl SphereCubeCollisionPlugin {
    pub(crate) const NAME: &str = "Sphere-cube collision";
}

impl Plugin for SphereCubeCollisionPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Time::<Fixed>::from_duration(STEP_INTERVAL))
            .init_resource::<Experiment>()
            .add_systems(Startup, view::spawn)
            .add_systems(FixedUpdate, advance_experiment)
            .add_systems(
                Update,
                (replay.run_if(replay_requested), view::sync).chain(),
            );
    }
}

fn advance_experiment(mut experiment: ResMut<Experiment>, time: Res<Time<Fixed>>) {
    if experiment.is_running() {
        experiment
            .advance(time.delta_secs_f64())
            .expect("the sphere-cube experiment should advance");
    };
}

fn replay(mut experiment: ResMut<Experiment>) {
    *experiment = Experiment::default();
}
