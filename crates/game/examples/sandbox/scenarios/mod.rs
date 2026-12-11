mod playback;
mod preview;
pub(crate) mod sphere_collision;
pub(crate) mod sphere_cube_collision;

#[cfg(test)]
mod test_support;

use std::time::Duration;

use bevy::prelude::*;

use crate::app::replay_requested;

fn install(app: &mut App, playback: playback::Playback, step_interval: Duration) -> &mut App {
    app.insert_resource(Time::<Fixed>::from_duration(step_interval))
        .insert_resource(playback)
        .add_systems(FixedUpdate, playback::advance)
        .add_systems(
            Update,
            (playback::replay.run_if(replay_requested), preview::sync).chain(),
        )
}
