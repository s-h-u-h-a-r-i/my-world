use bevy::prelude::*;
use simulation::physics::StepInterval;

use crate::app::replay_requested;

/// Fixed-length sandbox playback for an experiment with a reproducible starting state.
#[derive(Resource)]
pub(super) struct Playback<E: Send + Sync + 'static> {
    initial: E,
    current: E,
    total_steps: usize,
    remaining_steps: usize,
    advance_experiment: fn(&mut E, StepInterval),
}

impl<E: Clone + Send + Sync + 'static> Playback<E> {
    pub(super) fn new(
        initial: E,
        total_steps: usize,
        advance_experiment: fn(&mut E, StepInterval),
    ) -> Self {
        Self {
            current: initial.clone(),
            initial,
            total_steps,
            remaining_steps: total_steps,
            advance_experiment,
        }
    }

    pub(super) fn current(&self) -> &E {
        &self.current
    }

    pub(super) fn is_complete(&self) -> bool {
        self.remaining_steps == 0
    }
}

pub(super) fn install<E, Spawn, SyncView>(
    app: &mut App,
    playback: Playback<E>,
    fixed_time: Time<Fixed>,
    spawn_view: impl IntoSystem<(), (), Spawn>,
    sync_view: impl IntoSystem<(), (), SyncView>,
) where
    E: Clone + Send + Sync + 'static,
{
    app.insert_resource(fixed_time)
        .insert_resource(playback)
        .add_systems(Startup, spawn_view)
        .add_systems(FixedUpdate, advance::<E>)
        .add_systems(
            Update,
            (replay::<E>.run_if(replay_requested), sync_view).chain(),
        );
}

fn advance<E: Clone + Send + Sync + 'static>(
    mut playback: ResMut<Playback<E>>,
    time: Res<Time<Fixed>>,
) {
    if !playback.is_complete() {
        let advance_experiment = playback.advance_experiment;
        advance_experiment(&mut playback.current, StepInterval::from(time.delta()));
        playback.remaining_steps -= 1;
    }
}

fn replay<E: Clone + Send + Sync + 'static>(mut playback: ResMut<Playback<E>>) {
    playback.current = playback.initial.clone();
    playback.remaining_steps = playback.total_steps;
}
