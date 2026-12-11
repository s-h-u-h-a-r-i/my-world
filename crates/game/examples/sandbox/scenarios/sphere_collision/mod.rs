mod experiment;
mod view;

#[cfg(test)]
mod tests;

use bevy::prelude::*;

pub(crate) struct SphereCollisionPlugin;

impl SphereCollisionPlugin {
    pub(crate) const NAME: &str = "Sphere collision";
}

impl Plugin for SphereCollisionPlugin {
    fn build(&self, app: &mut App) {
        super::install(app, experiment::playback(), experiment::STEP_INTERVAL)
            .add_systems(Startup, view::spawn);
    }
}
