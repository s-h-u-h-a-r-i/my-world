use glam::DVec3;

/// Euclidean length without squaring the components first.
pub(super) fn euclidean_length(vector: DVec3) -> f64 {
    vector.x.hypot(vector.y).hypot(vector.z)
}
