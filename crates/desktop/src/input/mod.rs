mod resources;
mod settings;
mod systems;

#[cfg(test)]
mod tests;

use application::{ApplicationSystems, PlayerMovementRequested};
use bevy::input::InputSystems;
use bevy::prelude::*;

use crate::presentation::PlayerCameraSystems;
use resources::PointerCapture;

pub(crate) struct PlayerInputPlugin;

impl Plugin for PlayerInputPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PointerCapture>()
            .add_message::<PlayerMovementRequested>()
            .add_systems(
                PreUpdate,
                (systems::update_pointer_capture, systems::send_look_requests)
                    .chain()
                    .after(InputSystems)
                    .before(PlayerCameraSystems::ApplyLook),
            )
            .add_systems(
                PreUpdate,
                systems::send_movement_requests
                    .after(PlayerCameraSystems::ApplyLook)
                    .before(ApplicationSystems::RoutePlayerCommands),
            );
    }
}
