use bevy::prelude::*;

#[derive(Resource)]
pub(super) struct CharacterAssets {
    pub(super) mesh: Handle<Mesh>,
    pub(super) material: Handle<StandardMaterial>,
    pub(super) facing_indicator_mesh: Handle<Mesh>,
    pub(super) facing_indicator_material: Handle<StandardMaterial>,
}
