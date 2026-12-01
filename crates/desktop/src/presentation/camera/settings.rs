use bevy::prelude::*;

// Offset from the followed character in the prototype's fixed world axes.
pub(super) const POSITION_OFFSET_METRES: Vec3 = Vec3::new(0.75, 1.6, 3.0);

pub(super) const PITCH_DEGREES: f32 = -10.0;
pub(super) const VERTICAL_FIELD_OF_VIEW_DEGREES: f32 = 60.0;
