mod player_control;

pub use player_control::{ApplicationSystems, PlayedCharacter, PlayerMovementRequested};

use bevy_app::{App, Plugin};

pub struct ApplicationPlugin;

impl Plugin for ApplicationPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(player_control::PlayerControlPlugin);
    }
}
