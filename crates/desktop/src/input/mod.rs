mod resources;
mod settings;
mod systems;

#[cfg(test)]
mod tests;

use bevy::input::InputSystems;
use bevy::prelude::*;

use crate::presentation::PlayerCameraSystems;
use resources::PointerCapture;

pub(crate) struct PlayerInputPlugin;

impl Plugin for PlayerInputPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PointerCapture>().add_systems(
            PreUpdate,
            (systems::update_pointer_capture, systems::send_look_requests)
                .chain()
                .after(InputSystems)
                .before(PlayerCameraSystems::ApplyLook),
        );
    }
}
