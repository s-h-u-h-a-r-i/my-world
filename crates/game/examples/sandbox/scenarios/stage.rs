use bevy::prelude::*;

pub(super) struct Stage {
    pub(super) camera_position_metres: Vec3,
    pub(super) light: StageLight,
}

pub(super) struct StageLight {
    pub(super) position_metres: Vec3,
    pub(super) intensity_lumens: f32,
    pub(super) range_metres: f32,
}

impl StageLight {
    pub(super) const CUBE_SCENE: Self = Self {
        position_metres: Vec3::new(-3.0, 5.0, 5.0),
        intensity_lumens: 1_400_000.0,
        range_metres: 25.0,
    };
}

impl Stage {
    pub(super) fn spawn(&self, commands: &mut Commands) {
        commands.spawn((
            Camera3d::default(),
            Transform::from_translation(self.camera_position_metres)
                .looking_at(Vec3::ZERO, Vec3::Y),
        ));
        commands.spawn((
            PointLight {
                intensity: self.light.intensity_lumens,
                range: self.light.range_metres,
                ..default()
            },
            Transform::from_translation(self.light.position_metres),
        ));
    }
}
