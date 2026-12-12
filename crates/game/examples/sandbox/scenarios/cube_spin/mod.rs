mod experiment;
mod view;

#[cfg(test)]
mod tests;

use bevy::prelude::*;

use super::playback;

pub(crate) struct CubeSpinPlugin;

impl CubeSpinPlugin {
    pub(crate) const NAME: &str = "Cube spin";
}

impl Plugin for CubeSpinPlugin {
    fn build(&self, app: &mut App) {
        playback::install(
            app,
            experiment::playback(),
            Time::<Fixed>::from_duration(experiment::STEP_INTERVAL),
            view::spawn,
            view::sync,
        );
    }
}
