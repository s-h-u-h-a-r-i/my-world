use std::{error::Error, fmt, time::Duration};

use bevy::prelude::*;
use simulation::physics::StepInterval;

pub(super) const REPLAY_SHORTCUT: (KeyCode, &str) = (KeyCode::KeyR, "R");

/// Fixed-length sandbox playback for an experiment with a reproducible starting state.
#[derive(Resource)]
pub(super) struct Playback<E: Send + Sync + 'static> {
    initial: E,
    current: E,
    total_steps: usize,
    remaining_steps: usize,
    paused_after_error: bool,
    advance_experiment: fn(&E, StepInterval) -> Result<E>,
}

impl<E: Clone + Send + Sync + 'static> Playback<E> {
    pub(super) fn new(
        initial: E,
        total_steps: usize,
        advance_experiment: fn(&E, StepInterval) -> Result<E>,
    ) -> Self {
        Self {
            current: initial.clone(),
            initial,
            total_steps,
            remaining_steps: total_steps,
            paused_after_error: false,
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
    fixed_clock: Time<Fixed>,
    spawn_view: impl IntoSystem<(), (), Spawn>,
    sync_view: impl IntoSystem<(), (), SyncView>,
) where
    E: Clone + Send + Sync + 'static,
{
    app.insert_resource(fixed_clock)
        .insert_resource(playback)
        .add_systems(Startup, spawn_view)
        .add_systems(FixedUpdate, advance::<E>)
        .add_systems(
            Update,
            (replay::<E>.run_if(replay_requested), sync_view).chain(),
        );
}

pub(super) fn fixed_clock(
    interval: Duration,
) -> std::result::Result<Time<Fixed>, InvalidFixedInterval> {
    if interval.is_zero() {
        return Err(InvalidFixedInterval);
    }
    Ok(Time::from_duration(interval))
}

#[derive(Debug, PartialEq, Eq)]
pub(super) struct InvalidFixedInterval;

impl fmt::Display for InvalidFixedInterval {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("sandbox playback requires a positive fixed timestep")
    }
}

impl Error for InvalidFixedInterval {}

fn replay_requested(keyboard: Res<ButtonInput<KeyCode>>) -> bool {
    keyboard.just_pressed(REPLAY_SHORTCUT.0)
}

fn advance<E: Clone + Send + Sync + 'static>(
    mut playback: ResMut<Playback<E>>,
    time: Res<Time<Fixed>>,
) {
    if playback.is_complete() || playback.paused_after_error {
        return;
    }

    match (playback.advance_experiment)(&playback.current, StepInterval::from(time.delta())) {
        Ok(next) => {
            playback.current = next;
            playback.remaining_steps -= 1;
        }
        Err(error) => {
            bevy::log::error!(
                "Sandbox playback paused after a failed step. Replay to restart. {error}"
            );
            playback.paused_after_error = true;
        }
    }
}

fn replay<E: Clone + Send + Sync + 'static>(mut playback: ResMut<Playback<E>>) {
    playback.current = playback.initial.clone();
    playback.remaining_steps = playback.total_steps;
    playback.paused_after_error = false;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::{press_replay, tick};

    #[test]
    fn clock_requires_a_positive_interval() {
        assert_eq!(
            fixed_clock(Duration::ZERO).unwrap_err(),
            InvalidFixedInterval
        );
        let timestep = Duration::from_millis(10);
        assert_eq!(fixed_clock(timestep).unwrap().timestep(), timestep);
    }

    #[test]
    fn failed_step_keeps_the_last_state_and_step_budget() {
        let mut app = App::new();
        app.init_resource::<ButtonInput<KeyCode>>();
        install(
            &mut app,
            Playback::new(0_u32, 2, |state, _| match state {
                0 => Ok(1),
                _ => Err(std::io::Error::other("test step failure").into()),
            }),
            fixed_clock(Duration::from_millis(10)).unwrap(),
            || {},
            || {},
        );

        tick(&mut app, 3);

        let playback = app.world().resource::<Playback<u32>>();
        assert_eq!(*playback.current(), 1);
        assert_eq!(playback.remaining_steps, 1);
        assert!(playback.paused_after_error);

        press_replay(&mut app);
        let playback = app.world().resource::<Playback<u32>>();
        assert_eq!(*playback.current(), 0);
        assert_eq!(playback.remaining_steps, 2);
        assert!(!playback.paused_after_error);
    }
}
