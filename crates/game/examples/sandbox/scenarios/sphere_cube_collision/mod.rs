mod experiment;
mod view;

#[cfg(test)]
mod tests;

use bevy::prelude::*;

pub(crate) struct SphereCubeCollisionPlugin;

impl SphereCubeCollisionPlugin {
    pub(crate) const NAME: &str = "Sphere-cube collision";
}

impl Plugin for SphereCubeCollisionPlugin {
    fn build(&self, app: &mut App) {
        super::install(app, experiment::playback(), experiment::STEP_INTERVAL)
            .add_systems(Startup, view::spawn);
    }
}
