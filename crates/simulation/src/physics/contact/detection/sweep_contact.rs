use glam::DVec3;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SweepContact {
    /// Fraction of the translation interval elapsed at first contact.
    pub fraction: f64,
    /// World-space unit normal pointing toward the first collider.
    pub normal_toward_first: DVec3,
}
