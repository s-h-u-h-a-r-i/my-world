use bevy::prelude::*;

pub fn spawn_mesh(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    mesh: impl Into<Mesh>,
    material: StandardMaterial,
    transform: Transform,
) -> Entity {
    commands
        .spawn((
            Mesh3d(meshes.add(mesh)),
            MeshMaterial3d(materials.add(material)),
            transform,
        ))
        .id()
}
