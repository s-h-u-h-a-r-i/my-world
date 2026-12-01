use bevy::prelude::*;

pub(super) const BACKGROUND: Color = palette::BLUE_GRAY;
pub(super) const GROUND: Color = palette::GREEN;
pub(super) const SUN: Color = palette::WHITE;

pub(super) const GROUND_WIDTH_METRES: f32 = 20.0;
pub(super) const GROUND_DEPTH_METRES: f32 = 20.0;
pub(super) const GROUND_ROUGHNESS: f32 = 1.0;

pub(super) const SUN_ILLUMINANCE_LUX: f32 = 10_000.0;
pub(super) const SUN_DIRECTION: Vec3 = Vec3::new(-1.0, -2.0, -1.0);
