mod player_control;
mod session;

pub use player_control::{
    ApplicationSystems, PlayedCharacter, PlayerLookRequested, PlayerMovementRequested,
};
pub use session::SessionPlugin;

use bevy_app::{App, Plugin};

pub struct ApplicationPlugin;

impl Plugin for ApplicationPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(player_control::PlayerControlPlugin);
    }
}
