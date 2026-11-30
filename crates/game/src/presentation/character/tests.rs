use bevy::prelude::*;
use bevy::time::{TimePlugin, TimeUpdateStrategy};
use simulation::{GroundPosition, Locomotion, SimulationPlugin};

use super::components::CharacterVisual;
use super::systems::update_character_transforms;

const POSITION_TOLERANCE_METRES: f32 = 0.0001;

#[test]
fn visual_follows_simulated_movement_and_remains_at_arrival() {
    let mut app = App::new();

    app.add_plugins((TimePlugin, SimulationPlugin))
        .add_systems(Update, update_character_transforms)
        .insert_resource(TimeUpdateStrategy::FixedTimesteps(0));

    // Initialize time without advancing the simulation.
    app.update();

    let start = GroundPosition::new(2.0, -3.0);
    let destination = GroundPosition::new(5.0, 1.0);
    let speed_metres_per_second = 2.0;
    let origin_height_metres = 0.9;

    let rotation = Quat::from_rotation_y(0.7);
    let scale = Vec3::splat(1.2);

    let mut locomotion = Locomotion::new(speed_metres_per_second);
    locomotion.request_destination(destination);

    let character = app
        .world_mut()
        .spawn((
            start,
            locomotion,
            CharacterVisual {
                origin_height_metres,
            },
            Transform {
                translation: Vec3::ZERO,
                rotation,
                scale,
            },
        ))
        .id();

    app.insert_resource(TimeUpdateStrategy::FixedTimesteps(1));

    // The destination is five metres away. One second of movement
    // at two metres per second covers 2/5 of that distance.
    for _ in 0..20 {
        app.update();
    }

    let transform = app.world().get::<Transform>(character).unwrap();
    let expected = Vec3::new(3.2, origin_height_metres, -1.4);

    assert!(transform.translation.distance(expected) < POSITION_TOLERANCE_METRES);
    assert_eq!(transform.rotation, rotation);
    assert_eq!(transform.scale, scale);

    // Allow enough time to arrive and remain idle.
    for _ in 0..100 {
        app.update();
    }

    let position = app.world().get::<GroundPosition>(character).unwrap();
    let transform = app.world().get::<Transform>(character).unwrap();
    let locomotion = app.world().get::<Locomotion>(character).unwrap();

    assert_eq!(*position, destination);
    assert_eq!(locomotion.destination(), None);
    assert_eq!(
        transform.translation,
        Vec3::new(destination.x, origin_height_metres, destination.z)
    );
    assert_eq!(transform.rotation, rotation);
    assert_eq!(transform.scale, scale);
}
