/// A position relative to the camera. +X points right, +Y up, and +Z forward.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CameraPoint {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}
