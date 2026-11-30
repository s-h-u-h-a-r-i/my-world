use bevy_ecs::prelude::Component;

#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct GroundPosition {
    pub x: f32,
    pub z: f32,
}

impl GroundPosition {
    pub const fn new(x: f32, z: f32) -> Self {
        Self { x, z }
    }
}
