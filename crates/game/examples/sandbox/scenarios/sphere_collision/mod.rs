mod experiment;
mod view;

#[cfg(test)]
mod tests;

use bevy::prelude::*;

use crate::app::replay_requested;
use experiment::{CollisionExperiment, STEP_INTERVAL};

pub(crate) struct SphereCollisionPlugin;

impl SphereCollisionPlugin {
    pub(crate) const NAME: &str = "Sphere collision";
}

impl Plugin for SphereCollisionPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Time::<Fixed>::from_duration(STEP_INTERVAL))
            .init_resource::<CollisionExperiment>()
            .add_systems(Startup, view::spawn)
            .add_systems(FixedUpdate, advance_experiment)
            .add_systems(
                Update,
                (replay.run_if(replay_requested), view::sync).chain(),
            );
    }
}

fn advance_experiment(mut experiment: ResMut<CollisionExperiment>, time: Res<Time<Fixed>>) {
    if let Some(next) = experiment
        .advance(time.delta_secs_f64())
        .expect("the sphere collision scenario should be valid")
    {
        *experiment = next;
    }
}

fn replay(mut experiment: ResMut<CollisionExperiment>) {
    *experiment = CollisionExperiment::default();
}
