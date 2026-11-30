use bevy::prelude::*;

pub(super) fn spawn_ground(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let mesh = meshes.add(Plane3d::default().mesh().size(20.0, 20.0));

    let material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.18, 0.36, 0.20),
        perceptual_roughness: 1.0,
        ..default()
    });

    commands.spawn((
        Name::new("Ground"),
        Mesh3d(mesh),
        MeshMaterial3d(material),
        Transform::default(),
    ));
}
