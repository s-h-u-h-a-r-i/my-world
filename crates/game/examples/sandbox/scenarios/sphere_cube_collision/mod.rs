mod experiment;
mod view;

#[cfg(test)]
mod tests;

use std::time::Duration;

use bevy::prelude::*;

use super::collision::{Collision, view as collision_view};
use crate::playback::{self, Playback};

pub(crate) const NAME: &str = "Sphere-cube collision";
const STEP_INTERVAL: Duration = Duration::from_millis(20);
const PLAYBACK_STEPS: usize = 100;

pub(crate) fn install(app: &mut App) -> Result<()> {
    let clock =
        playback::fixed_clock(STEP_INTERVAL).context("could not configure playback timing")?;
    playback::install(
        app,
        Playback::new(experiment::initial()?, PLAYBACK_STEPS, Collision::advance),
        clock,
        view::spawn,
        collision_view::sync,
    );
    Ok(())
}
