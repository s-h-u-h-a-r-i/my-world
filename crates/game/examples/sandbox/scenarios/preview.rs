use bevy::prelude::*;

use super::collision::{CollisionPlayback, Participant};

pub(super) struct Stage {
    pub(super) camera_position_metres: Vec3,
    pub(super) light_position_metres: Vec3,
    pub(super) light_intensity_lumens: f32,
    pub(super) light_range_metres: f32,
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
                intensity: self.light_intensity_lumens,
                range: self.light_range_metres,
                ..default()
            },
            Transform::from_translation(self.light_position_metres),
        ));
    }
}

#[derive(Component)]
pub(super) struct BodyView(pub(super) Participant);

pub(super) fn sync(
    playback: Res<CollisionPlayback>,
    mut views: Query<(&BodyView, &mut Transform)>,
) {
    if !playback.is_changed() {
        return;
    }

    for (view, mut transform) in &mut views {
        transform.translation = playback.current().position_metres(view.0).as_vec3();
    }
}
