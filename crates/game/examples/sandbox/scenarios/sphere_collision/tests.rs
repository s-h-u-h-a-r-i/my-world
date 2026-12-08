use super::{CollisionExperiment, SphereCollisionPlugin, view::SphereView};
use bevy::prelude::*;

fn test_app() -> App {
    let mut app = App::new();
    app.init_resource::<Assets<Mesh>>()
        .init_resource::<Assets<StandardMaterial>>()
        .init_resource::<ButtonInput<KeyCode>>()
        .add_plugins(SphereCollisionPlugin);
    app.update();
    app
}

fn tick(app: &mut App, count: usize) {
    let world = app.world_mut();
    let mut time = world.resource_mut::<Time<Fixed>>();
    let interval = time.timestep();
    time.advance_by(interval);
    for _ in 0..count {
        world.run_schedule(FixedUpdate);
    }
    app.update();
}

fn visible_x_positions(app: &mut App) -> Vec<f32> {
    let world = app.world_mut();
    let mut query = world.query::<(&SphereView, &Mesh3d, &Transform)>();
    let mut spheres: Vec<_> = query
        .iter(world)
        .map(|(view, _, transform)| (view.body_index, transform.translation.x))
        .collect();
    spheres.sort_by_key(|(index, _)| *index);
    spheres.into_iter().map(|(_, x)| x).collect()
}

#[test]
fn spawns_a_camera_and_two_spheres_at_the_initial_positions() {
    let mut app = test_app();
    assert_eq!(visible_x_positions(&mut app), [-3.0, 3.0]);
    let world = app.world_mut();
    assert_eq!(world.query::<&Camera3d>().iter(world).count(), 1);
}

#[test]
fn fixed_ticks_drive_the_visible_spheres_and_end_the_scenario() {
    let mut app = test_app();
    tick(&mut app, 100);
    assert_eq!(visible_x_positions(&mut app), [-1.0, 1.0]);
    tick(&mut app, 75);
    assert_eq!(visible_x_positions(&mut app), [-2.0, 2.0]);
    assert!(app.world().resource::<CollisionExperiment>().is_complete());
}

#[test]
fn replay_key_restores_the_start_and_repeats_the_same_result() {
    let mut app = test_app();
    tick(&mut app, 150);
    let first_run = *app.world().resource::<CollisionExperiment>().bodies();

    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::KeyR);
    app.update();
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .reset_all();

    assert_eq!(visible_x_positions(&mut app), [-3.0, 3.0]);
    assert!(!app.world().resource::<CollisionExperiment>().is_complete());
    tick(&mut app, 150);
    assert_eq!(
        *app.world().resource::<CollisionExperiment>().bodies(),
        first_run
    );
}
