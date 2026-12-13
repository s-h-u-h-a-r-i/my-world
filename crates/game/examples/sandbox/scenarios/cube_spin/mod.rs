mod experiment;
mod view;

#[cfg(test)]
mod tests;

use std::time::Duration;

use bevy::prelude::*;

use crate::playback::{self, Playback};
use experiment::Experiment;

pub(crate) const NAME: &str = "Cube spin";
const STEP_INTERVAL: Duration = Duration::from_millis(20);
const PLAYBACK_STEPS: usize = 100;

pub(crate) fn install(app: &mut App) -> Result<()> {
    let clock =
        playback::fixed_clock(STEP_INTERVAL).context("could not configure playback timing")?;
    playback::install(
        app,
        Playback::new(Experiment::initial()?, PLAYBACK_STEPS, Experiment::advance),
        clock,
        view::spawn,
        view::sync,
    );
    Ok(())
}
