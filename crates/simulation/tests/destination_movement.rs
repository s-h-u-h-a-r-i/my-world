use bevy_app::App;
use bevy_ecs::prelude::Entity;
use bevy_time::{TimePlugin, TimeUpdateStrategy};

use simulation::{GroundPosition, Locomotion, SimulationPlugin};

/// Runs the real simulation plugins with controlled time and no window.
fn simulation() -> App {
    let mut app = App::new();
    app.add_plugins((TimePlugin, SimulationPlugin));

    // Initialize the application's clocks before measuring simulated time.
    app.insert_resource(TimeUpdateStrategy::FixedTimesteps(0));
    app.update();
    app.insert_resource(TimeUpdateStrategy::FixedTimesteps(1));

    app
}

fn spawn_walker(app: &mut App, start: GroundPosition, speed: f32) -> Entity {
    app.world_mut().spawn((start, Locomotion::new(speed))).id()
}

fn advance(app: &mut App, steps: usize) {
    for _ in 0..steps {
        app.update();
    }
}

fn request_destination(app: &mut App, entity: Entity, target: GroundPosition) {
    app.world_mut()
        .get_mut::<Locomotion>(entity)
        .expect("walker should have locomotion")
        .request_destination(target);
}

fn position(app: &App, entity: Entity) -> GroundPosition {
    *app.world()
        .get::<GroundPosition>(entity)
        .expect("walker should have a ground position")
}

fn destination(app: &App, entity: Entity) -> Option<GroundPosition> {
    app.world()
        .get::<Locomotion>(entity)
        .expect("walker should have locomotion")
        .destination()
}

fn assert_position_close(actual: GroundPosition, expected: GroundPosition) {
    // Metres: tolerate small rounding errors in intermediate f32 positions.
    let tolerance = 0.0001;
    assert!(
        (actual.x - expected.x).abs() < tolerance && (actual.z - expected.z).abs() < tolerance,
        "expected {expected:?}, got {actual:?}"
    );
}

#[test]
fn walker_without_a_destination_remains_idle() {
    let mut app = simulation();
    let start = GroundPosition::new(2.0, -3.0);
    let walker = spawn_walker(&mut app, start, 2.0);

    advance(&mut app, 100);

    assert_eq!(position(&app, walker), start);
    assert_eq!(destination(&app, walker), None);
}

#[test]
fn walker_moves_at_its_speed_including_diagonally() {
    let mut app = simulation();
    let walker = spawn_walker(&mut app, GroundPosition::new(0.0, 0.0), 2.0);
    let target = GroundPosition::new(3.0, 4.0);
    request_destination(&mut app, walker, target);

    // The simulation contract is 20 steps per second. The destination is
    // five metres away, so two metres of travel covers 2/5 of that route.
    advance(&mut app, 20);

    assert_position_close(position(&app, walker), GroundPosition::new(1.2, 1.6));
    assert_eq!(destination(&app, walker), Some(target));
}

#[test]
fn walker_stops_at_an_arrival_between_steps_and_stays_idle() {
    let mut app = simulation();
    let walker = spawn_walker(&mut app, GroundPosition::new(0.0, 0.0), 3.0);
    let target = GroundPosition::new(1.0, 0.0);
    request_destination(&mut app, walker, target);

    // Each step permits 0.15 metres. After six steps, arrival is still ahead.
    advance(&mut app, 6);
    assert_position_close(position(&app, walker), GroundPosition::new(0.9, 0.0));
    assert_eq!(destination(&app, walker), Some(target));

    // The next step must stop at 1.0 metres rather than overshoot to 1.05.
    advance(&mut app, 1);
    assert_eq!(position(&app, walker), target);
    assert_eq!(destination(&app, walker), None);

    advance(&mut app, 100);
    assert_eq!(position(&app, walker), target);
    assert_eq!(destination(&app, walker), None);
}

#[test]
fn a_new_destination_replaces_the_previous_instruction() {
    let mut app = simulation();
    let walker = spawn_walker(&mut app, GroundPosition::new(0.0, 0.0), 2.0);
    request_destination(&mut app, walker, GroundPosition::new(10.0, 0.0));
    advance(&mut app, 20);

    let turning_point = position(&app, walker);
    assert_position_close(turning_point, GroundPosition::new(2.0, 0.0));

    let replacement = GroundPosition::new(turning_point.x, -10.0);
    request_destination(&mut app, walker, replacement);
    advance(&mut app, 20);

    assert_position_close(
        position(&app, walker),
        GroundPosition::new(turning_point.x, -2.0),
    );
    assert_eq!(destination(&app, walker), Some(replacement));
}

#[test]
fn requesting_the_current_position_finishes_without_moving() {
    let mut app = simulation();
    let start = GroundPosition::new(2.0, 3.0);
    let walker = spawn_walker(&mut app, start, 2.0);
    request_destination(&mut app, walker, start);

    advance(&mut app, 1);

    assert_eq!(position(&app, walker), start);
    assert_eq!(destination(&app, walker), None);
}

#[test]
fn walkers_follow_their_own_destinations_and_speeds() {
    let mut app = simulation();
    let first = spawn_walker(&mut app, GroundPosition::new(0.0, 0.0), 1.0);
    let second = spawn_walker(&mut app, GroundPosition::new(5.0, 5.0), 2.0);
    let idle_start = GroundPosition::new(-2.0, -2.0);
    let idle = spawn_walker(&mut app, idle_start, 3.0);

    let first_target = GroundPosition::new(10.0, 0.0);
    let second_target = GroundPosition::new(5.0, -5.0);
    request_destination(&mut app, first, first_target);
    request_destination(&mut app, second, second_target);

    advance(&mut app, 20);

    assert_position_close(position(&app, first), GroundPosition::new(1.0, 0.0));
    assert_position_close(position(&app, second), GroundPosition::new(5.0, 3.0));
    assert_eq!(position(&app, idle), idle_start);
    assert_eq!(destination(&app, first), Some(first_target));
    assert_eq!(destination(&app, second), Some(second_target));
    assert_eq!(destination(&app, idle), None);
}
