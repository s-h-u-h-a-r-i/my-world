mod components;
mod settings;
mod systems;

#[cfg(test)]
mod tests;

pub use components::{BodyFacing, BodyTurning, LookIntent};

use bevy_app::{App, FixedUpdate, Plugin};

pub(crate) struct FacingPlugin;

impl Plugin for FacingPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(FixedUpdate, systems::turn_toward_look);
    }
}
