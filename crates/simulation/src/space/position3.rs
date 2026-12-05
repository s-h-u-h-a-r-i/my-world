use crate::Vector3;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Position3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

impl Position3 {
    pub const fn new(x: f64, y: f64, z: f64) -> Self {
        Self { x, y, z }
    }

    pub(crate) const fn is_finite(self) -> bool {
        self.x.is_finite() && self.y.is_finite() && self.z.is_finite()
    }

    pub(crate) const fn displacement_to(self, destination: Self) -> Vector3 {
        Vector3::new(
            destination.x - self.x,
            destination.y - self.y,
            destination.z - self.z,
        )
    }

    pub(crate) const fn translated_by(self, offset: Vector3) -> Self {
        Self::new(self.x + offset.x, self.y + offset.y, self.z + offset.z)
    }
}
