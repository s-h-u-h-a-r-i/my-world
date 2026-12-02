use bevy::prelude::*;

#[derive(Component)]
pub(super) struct CharacterVisual {
    // Distance from the feet to the mesh's origin, in metres.
    pub(super) origin_height_metres: f32,
}

#[derive(Component)]
pub(super) struct FacingIndicator;
