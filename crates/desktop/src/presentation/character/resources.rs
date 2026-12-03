use bevy::prelude::*;
use std::collections::HashMap;

#[derive(Resource)]
pub(super) struct CharacterAssets {
    pub(super) meshes: HashMap<(u32, u32), Handle<Mesh>>,
    pub(super) material: Handle<StandardMaterial>,
    pub(super) facing_indicator_mesh: Handle<Mesh>,
    pub(super) facing_indicator_material: Handle<StandardMaterial>,
}
