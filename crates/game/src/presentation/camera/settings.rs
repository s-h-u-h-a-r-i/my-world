//! Camera tuning values. Distances are metres; angles use the stated units.

use bevy::prelude::Vec3;

pub(super) const CAMERA_FOCUS_METRES: Vec3 = Vec3::ZERO;

pub(super) const INITIAL_YAW_DEGREES: f32 = 45.0;
pub(super) const INITIAL_ZOOM: f32 = 0.75;

pub(super) const ZOOM_MIN: f32 = 0.0;
pub(super) const ZOOM_MAX: f32 = 1.0;
pub(super) const ZOOM_HALF_LIFE_SECONDS: f32 = 0.08;
pub(super) const ZOOM_SETTLE_THRESHOLD: f32 = 0.0001;

pub(super) const NEAR_DISTANCE_METRES: f32 = 4.0;
pub(super) const FAR_DISTANCE_METRES: f32 = 40.0;
pub(super) const NEAR_ELEVATION_DEGREES: f32 = 15.0;
pub(super) const FAR_ELEVATION_DEGREES: f32 = 60.0;

pub(super) const ORBIT_DEGREES_PER_PIXEL: f32 = 0.25;
pub(super) const ZOOM_PER_SCROLL_LINE: f32 = 0.08;
pub(super) const SCROLL_PIXELS_PER_LINE: f32 = 40.0;

pub(super) const SPEED_SAMPLE_WINDOW_SECONDS: f32 = 0.05;
pub(super) const COAST_LAUNCH_SPEED_DEGREES_PER_SECOND: f32 = 20.0;
pub(super) const COAST_HALF_LIFE_SECONDS: f32 = 0.15;
pub(super) const COAST_STOP_SPEED_DEGREES_PER_SECOND: f32 = 0.5;
