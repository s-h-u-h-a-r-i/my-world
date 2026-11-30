use bevy::prelude::*;

const GROUND: Color = palette::GREEN;

const GROUND_WIDTH_METRES: f32 = 20.0;
const GROUND_DEPTH_METRES: f32 = 20.0;

const GROUND_ROUGHNESS: f32 = 1.0;

pub(super) fn spawn_ground(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let mesh = meshes.add(
        Plane3d::default()
            .mesh()
            .size(GROUND_WIDTH_METRES, GROUND_DEPTH_METRES),
    );

    let material = materials.add(StandardMaterial {
        base_color: GROUND,
        perceptual_roughness: GROUND_ROUGHNESS,
        ..default()
    });

    commands.spawn((
        Name::new("Ground"),
        Mesh3d(mesh),
        MeshMaterial3d(material),
        Transform::IDENTITY,
    ));
}
