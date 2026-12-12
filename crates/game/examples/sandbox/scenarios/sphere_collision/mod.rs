mod experiment;
mod view;

#[cfg(test)]
mod tests;

use bevy::prelude::*;

use super::{playback, preview};

pub(crate) struct SphereCollisionPlugin;

impl SphereCollisionPlugin {
    pub(crate) const NAME: &str = "Sphere collision";
}

impl Plugin for SphereCollisionPlugin {
    fn build(&self, app: &mut App) {
        playback::install(
            app,
            experiment::playback(),
            Time::<Fixed>::from_duration(experiment::STEP_INTERVAL),
            view::spawn,
            preview::sync,
        );
    }
}
