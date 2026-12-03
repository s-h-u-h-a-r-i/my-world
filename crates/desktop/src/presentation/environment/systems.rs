use super::components::GroundVisual;
use super::settings::*;
use bevy::prelude::*;
use simulation::{Ground, WorldPosition};

pub(super) fn add_ground_visuals(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    grounds: Query<(Entity, &Ground, &WorldPosition), Without<GroundVisual>>,
) {
    for (entity, ground, position) in &grounds {
        let mesh = meshes.add(
            Plane3d::default()
                .mesh()
                .size(ground.width_metres(), ground.depth_metres()),
        );
        let material = materials.add(StandardMaterial {
            base_color: GROUND,
            perceptual_roughness: GROUND_ROUGHNESS,
            ..default()
        });

        commands.entity(entity).insert((
            Name::new("Ground"),
            GroundVisual,
            Mesh3d(mesh),
            MeshMaterial3d(material),
            Transform::from_translation(position.coordinates().as_vec3()),
        ));
    }
}

pub(super) fn spawn_lighting(mut commands: Commands) {
    commands.spawn((
        Name::new("Sun"),
        DirectionalLight {
            color: SUN,
            illuminance: SUN_ILLUMINANCE_LUX,
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::IDENTITY.looking_to(SUN_DIRECTION, Vec3::Y),
    ));
}
