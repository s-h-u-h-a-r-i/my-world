use bevy::prelude::*;

/// Spawns a renderable sphere with the supplied material and transform.
pub fn spawn_sphere(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    sphere: Sphere,
    material: StandardMaterial,
    transform: Transform,
) -> Entity {
    commands
        .spawn((
            Mesh3d(meshes.add(sphere)),
            MeshMaterial3d(materials.add(material)),
            transform,
        ))
        .id()
}
