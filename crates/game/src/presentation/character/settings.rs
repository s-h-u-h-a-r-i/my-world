use bevy::prelude::*;
use simulation::GroundPosition;

pub(super) const CHARACTER: Color = palette::WHITE;

pub(super) const STARTING_POSITION: GroundPosition = GroundPosition::new(0.0, 0.0);

pub(super) const HEIGHT_METRES: f32 = 1.8;
pub(super) const RADIUS_METRES: f32 = 0.3;

pub(super) const ROUGHNESS: f32 = 1.0;
