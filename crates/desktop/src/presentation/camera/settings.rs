use bevy::prelude::*;

// Point about which the camera orbits, relative to the character's feet.
pub(super) const PIVOT_OFFSET_METRES: Vec3 = Vec3::new(0.0, 1.6, 0.0);

// Camera-local offset: right, up, behind.
pub(super) const POSITION_OFFSET_METRES: Vec3 = Vec3::new(0.75, 0.0, 3.0);

pub(super) const INITIAL_YAW_DEGREES: f32 = 0.0;
pub(super) const INITIAL_PITCH_DEGREES: f32 = -10.0;

// Negative pitch looks down. The upward limit keeps this prototype's
// camera above the flat ground until collision handling is implemented.
pub(super) const MIN_PITCH_DEGREES: f32 = -70.0;
pub(super) const MAX_PITCH_DEGREES: f32 = 25.0;

pub(super) const VERTICAL_FIELD_OF_VIEW_DEGREES: f32 = 60.0;
