use bevy::prelude::*;
use simulation::{Character, DVec3, WorldPosition};

use super::CharacterPresentationPlugin;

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
            .query_filtered::<Entity, With<Mesh3d>>()
            .iter(world)
            .count(),
        2
    );
}

#[test]
fn visuals_attach_to_existing_characters_share_assets_and_follow_world_positions() {
    let mut app = App::new();

    app.init_resource::<Assets<Mesh>>()
        .init_resource::<Assets<StandardMaterial>>()
        .add_plugins(CharacterPresentationPlugin);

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
    assert_eq!(app.world().resource::<Assets<Mesh>>().len(), 1);
    assert_eq!(app.world().resource::<Assets<StandardMaterial>>().len(), 1);

    let initial = app.world().get::<Transform>(first).unwrap().translation;

    *app.world_mut().get_mut::<WorldPosition>(first).unwrap() =
        WorldPosition::new(DVec3::new(2.0, 1.0, -3.0));

    app.update();
    app.update();

    let actual = app.world().get::<Transform>(first).unwrap().translation;

    assert!(actual.distance(initial + Vec3::new(2.0, 1.0, -3.0)) < 0.0001);

    assert_character_counts(&mut app);
    assert_eq!(app.world().resource::<Assets<Mesh>>().len(), 1);
    assert_eq!(app.world().resource::<Assets<StandardMaterial>>().len(), 1);
}
