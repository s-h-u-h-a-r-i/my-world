use bevy_ecs::prelude::Component;

#[derive(Component, Debug, Clone, Copy)]
pub struct Ground {
    pub(crate) width_metres: f32,
    pub(crate) depth_metres: f32,
    pub(crate) thickness_metres: f32,
}

impl Ground {
    pub fn new(width_metres: f32, depth_metres: f32, thickness_metres: f32) -> Self {
        assert!(
            [width_metres, depth_metres, thickness_metres]
                .iter()
                .all(|value| value.is_finite() && *value > 0.0)
        );

        Self {
            width_metres,
            depth_metres,
            thickness_metres,
        }
    }

    pub fn width_metres(self) -> f32 {
        self.width_metres
    }

    pub fn depth_metres(self) -> f32 {
        self.depth_metres
    }
}
