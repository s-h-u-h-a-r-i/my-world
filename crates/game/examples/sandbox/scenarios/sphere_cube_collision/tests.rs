use bevy::prelude::*;

use super::{SphereCubeCollisionPlugin, experiment::Body, view::BodyView};

const POSITION_TOLERANCE_METRES: f32 = 1e-5;

#[test]
fn displays_the_centred_collision_and_replays_it() {
    let mut app = App::new();
    app.init_resource::<Assets<Mesh>>()
        .init_resource::<Assets<StandardMaterial>>()
        .init_resource::<ButtonInput<KeyCode>>()
        .add_plugins(SphereCubeCollisionPlugin);
    app.update();

    check_positions(app.world_mut(), -3.75, 0.0);
    advance_for(&mut app, 2.0);
    // The sphere reaches the cube at one second, then the cube travels 2 m.
    check_positions(app.world_mut(), -1.75, 2.0);

    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::KeyR);
    app.update();
    check_positions(app.world_mut(), -3.75, 0.0);
}

fn advance_for(app: &mut App, elapsed_seconds: f64) {
    let mut time = app.world_mut().resource_mut::<Time<Fixed>>();
    let interval = time.timestep();
    time.advance_by(interval);
    let ticks = (elapsed_seconds / interval.as_secs_f64()).round() as usize;
    for _ in 0..ticks {
        app.world_mut().run_schedule(FixedUpdate);
    }
    app.update();
}

fn check_positions(world: &mut World, sphere_x_metres: f32, cube_x_metres: f32) {
    let mut query = world.query::<(&BodyView, &Transform)>();
    let mut sphere = None;
    let mut cube = None;
    for (view, transform) in query.iter(world) {
        match view.0 {
            Body::Sphere => sphere = Some(transform.translation),
            Body::Cube => cube = Some(transform.translation),
        }
    }
    assert!(
        sphere
            .unwrap()
            .abs_diff_eq(Vec3::X * sphere_x_metres, POSITION_TOLERANCE_METRES)
    );
    assert!(
        cube.unwrap()
            .abs_diff_eq(Vec3::X * cube_x_metres, POSITION_TOLERANCE_METRES)
    );
}
