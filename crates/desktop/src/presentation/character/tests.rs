use bevy::prelude::*;
use bevy::transform::TransformPlugin;
use simulation::{BodyFacing, Character, DVec3, WorldPosition};

use super::CharacterPresentationPlugin;
use super::components::{CharacterVisual, FacingIndicator};

fn assert_character_counts(app: &mut App) {
    let world = app.world_mut();

    assert_eq!(
        world
            .query_filtered::<Entity, With<Character>>()
            .iter(world)
            .count(),
        2
    );
    assert_eq!(
        world
            .query_filtered::<Entity, With<CharacterVisual>>()
            .iter(world)
            .count(),
        2
    );
    assert_eq!(
        world
            .query_filtered::<Entity, With<FacingIndicator>>()
            .iter(world)
            .count(),
        2
    );
    assert_eq!(
        world
            .query_filtered::<Entity, With<Mesh3d>>()
            .iter(world)
            .count(),
        4
    );
    assert_eq!(world.resource::<Assets<Mesh>>().len(), 2);
    assert_eq!(world.resource::<Assets<StandardMaterial>>().len(), 2);
}

#[test]
fn visuals_share_assets_and_follow_authoritative_position_and_facing() {
    let mut app = App::new();

    app.init_resource::<Assets<Mesh>>()
        .init_resource::<Assets<StandardMaterial>>()
        .add_plugins((TransformPlugin, CharacterPresentationPlugin));

    let first = app
        .world_mut()
        .spawn((Character, WorldPosition::new(DVec3::ZERO)))
        .id();
    let second = app
        .world_mut()
        .spawn((Character, WorldPosition::new(DVec3::X)))
        .id();
    let unrelated = app.world_mut().spawn(WorldPosition::new(DVec3::ZERO)).id();

    app.update();

    assert_character_counts(&mut app);
    assert!(app.world().get::<Mesh3d>(unrelated).is_none());
    assert_eq!(
        app.world().get::<Mesh3d>(first).unwrap().0,
        app.world().get::<Mesh3d>(second).unwrap().0
    );

    let initial = app.world().get::<Transform>(first).unwrap().translation;
    let facing = BodyFacing::from_yaw_radians(std::f64::consts::FRAC_PI_2);

    *app.world_mut().get_mut::<WorldPosition>(first).unwrap() =
        WorldPosition::new(DVec3::new(2.0, 1.0, -3.0));
    *app.world_mut().get_mut::<BodyFacing>(first).unwrap() = facing;

    app.update();
    app.update();

    let transform = app.world().get::<Transform>(first).unwrap();
    let expected_forward = facing.forward().as_vec3();

    assert!(
        transform
            .translation
            .distance(initial + Vec3::new(2.0, 1.0, -3.0))
            < 0.0001
    );
    assert!(transform.forward().distance(expected_forward) < 0.0001);
    assert!(
        app.world()
            .get::<Transform>(second)
            .unwrap()
            .forward()
            .distance(Vec3::NEG_Z)
            < 0.0001
    );

    let world = app.world_mut();
    let mut indicators =
        world.query_filtered::<(&ChildOf, &GlobalTransform), With<FacingIndicator>>();
    let (_, indicator_transform) = indicators
        .iter(world)
        .find(|(parent, _)| parent.parent() == first)
        .unwrap();

    // The cone's +Y axis is its tip direction, after all parent transforms.
    let indicator_forward = indicator_transform.transform_vector(Vec3::Y).normalize();
    assert!(indicator_forward.distance(expected_forward) < 0.0001);

    assert_character_counts(&mut app);
}
