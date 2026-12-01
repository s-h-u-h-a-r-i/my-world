use bevy::prelude::*;

#[derive(Resource)]
pub(super) struct CharacterAssets {
    pub(super) mesh: Handle<Mesh>,
    pub(super) material: Handle<StandardMaterial>,
}
