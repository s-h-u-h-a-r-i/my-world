mod settings;
mod systems;

use bevy::prelude::*;

pub(super) struct CharacterPlugin;

impl Plugin for CharacterPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, systems::spawn_character);
    }
}
