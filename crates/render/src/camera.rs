//! Perspective projection from camera coordinates to viewport pixels.

use std::f64::consts::PI;

use crate::ViewportSize;

/// A position relative to the camera. +X points right, +Y up, and +Z forward.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CameraPoint {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

/// Subpixel coordinates measured right and down from the viewport's top-left.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScreenPosition {
    pub x: f64,
    pub y: f64,
}

#[derive(Clone, Copy, Debug)]
pub struct PerspectiveProjection {
    vertical_scale: f64,
}

impl PerspectiveProjection {
    pub fn new(vertical_fov_radians: f64) -> Option<Self> {
        if !(vertical_fov_radians > 0.0 && vertical_fov_radians < PI) {
            return None;
        }

        let vertical_scale = (vertical_fov_radians * 0.5).tan().recip();
        vertical_scale
            .is_finite()
            .then_some(Self { vertical_scale })
    }

    /// Projects a point in front of the camera into the viewport's coordinate space.
    ///
    /// A finite result can lie outside the viewport. An empty viewport, a point
    /// on or behind the camera plane, or non-finite coordinates return `None`.
    pub fn project_to_viewport(
        &self,
        point: CameraPoint,
        viewport: ViewportSize,
    ) -> Option<ScreenPosition> {
        let CameraPoint { x, y, z } = point;
        if viewport.is_empty() || z <= 0.0 || !x.is_finite() || !y.is_finite() || !z.is_finite() {
            return None;
        }

        let half_width = f64::from(viewport.width) * 0.5;
        let half_height = f64::from(viewport.height) * 0.5;
        let screen_x = half_width + (x / z * self.vertical_scale) * half_height;
        let screen_y = half_height - (y / z * self.vertical_scale) * half_height;

        (screen_x.is_finite() && screen_y.is_finite()).then_some(ScreenPosition {
            x: screen_x,
            y: screen_y,
        })
    }
}
