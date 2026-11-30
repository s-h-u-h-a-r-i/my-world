mod components;
mod settings;
mod systems;

use bevy::prelude::*;

#[cfg(test)]
mod tests;

pub(super) struct CharacterPlugin;

impl Plugin for CharacterPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, systems::spawn_character)
            .add_systems(Update, systems::update_character_transforms);
    }
}
