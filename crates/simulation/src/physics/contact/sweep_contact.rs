use glam::DVec3;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SweepContact {
    pub fraction: f64,
    pub normal_toward_first: DVec3,
}
