use bevy::prelude::*;

#[derive(Component)]
pub(super) struct CharacterVisual {
    // Distance form the feet to the mesh's origin, in metres.
    pub(super) origin_height_metres: f32,
}
