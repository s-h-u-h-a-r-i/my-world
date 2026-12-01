mod components;
mod resources;
mod settings;
mod systems;

#[cfg(test)]
mod tests;

use bevy::prelude::*;

pub(super) struct CharacterPresentationPlugin;

impl Plugin for CharacterPresentationPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, systems::create_character_assets)
            .add_systems(
                Update,
                (
                    systems::add_character_visuals,
                    systems::update_character_transforms,
                )
                    .chain(),
            );
    }
}
