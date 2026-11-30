use bevy_ecs::prelude::Component;
use bevy_math::DVec3;

#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct WorldPosition(DVec3);

impl WorldPosition {
    pub fn new(coordinates: DVec3) -> Self {
        assert!(coordinates.is_finite(), "world position must be finite");
        Self(coordinates)
    }

    pub fn coordinates(self) -> DVec3 {
        self.0
    }

    pub(crate) fn translate(&mut self, displacement: DVec3) {
        *self = Self::new(self.0 + displacement);
    }
}
