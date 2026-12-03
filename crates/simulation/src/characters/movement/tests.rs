use crate::{
    Character, CharacterBody, DVec3, Ground, Motion, MovementIntent, MovementSpeed,
    SimulationPlugin, WorldPosition,
};
use bevy_app::App;
use bevy_time::{TimePlugin, TimeUpdateStrategy};

fn simulation() -> App {
    let mut app = App::new();

    app.add_plugins(bevy_app::TaskPoolPlugin::default());
    app.add_plugins((TimePlugin, SimulationPlugin, crate::PhysicsPlugin))
        .insert_resource(TimeUpdateStrategy::FixedTimesteps(0));

    app.world_mut().spawn((
        Ground::new(100.0, 100.0, 1.0),
        WorldPosition::new(DVec3::ZERO),
    ));

    app.finish();
    app.cleanup();
    app.update();
    app.insert_resource(TimeUpdateStrategy::FixedTimesteps(1));

    app
}

fn spawn(app: &mut App, mass: f32, position: DVec3) -> bevy_ecs::entity::Entity {
    app.world_mut()
        .spawn((
            Character,
            CharacterBody::new(mass, 1.8, 0.3),
            WorldPosition::new(position),
            MovementIntent::default(),
            MovementSpeed::new(2.0),
        ))
        .id()
}

fn advance(app: &mut App, ticks: usize) {
    for _ in 0..ticks {
        app.update();
    }
}

fn velocity(app: &App, entity: bevy_ecs::entity::Entity) -> DVec3 {
    app.world()
        .get::<Motion>(entity)
        .unwrap()
        .velocity_metres_per_second()
}

#[test]
fn gravity_and_collision_bring_a_falling_character_to_rest() {
    let mut app = simulation();
    let entity = spawn(&mut app, 75.0, DVec3::Y * 3.0);

    advance(&mut app, 10);
    assert!(velocity(&app, entity).y < -1.0);

    advance(&mut app, 230);

    let feet = app
        .world()
        .get::<WorldPosition>(entity)
        .unwrap()
        .coordinates();

    assert!(feet.y.abs() < 0.03, "{feet:?}");
    assert!(velocity(&app, entity).length() < 0.05);
}

#[test]
fn drive_accelerates_and_mass_changes_acceleration() {
    let mut app = simulation();
    let light = spawn(&mut app, 75.0, DVec3::NEG_X * 2.0);
    let heavy = spawn(&mut app, 150.0, DVec3::X * 2.0);

    advance(&mut app, 60);

    for entity in [light, heavy] {
        *app.world_mut().get_mut::<MovementIntent>(entity).unwrap() = MovementIntent::new(DVec3::Z);
    }

    advance(&mut app, 1);

    assert!(velocity(&app, light).z > 0.0 && velocity(&app, light).z < 2.0);
    assert!(((velocity(&app, light).z - velocity(&app, heavy).z) - 0.05).abs() < 0.01);

    advance(&mut app, 90);

    assert!((velocity(&app, light).z - 2.0).abs() < 0.02);
}

#[test]
fn release_coasts_and_opposing_input_brakes_more_strongly() {
    let mut app = simulation();
    let released = spawn(&mut app, 75.0, DVec3::NEG_X * 2.0);
    let braking = spawn(&mut app, 75.0, DVec3::X * 2.0);

    advance(&mut app, 60);

    for entity in [released, braking] {
        *app.world_mut().get_mut::<MovementIntent>(entity).unwrap() = MovementIntent::new(DVec3::Z);
    }

    advance(&mut app, 60);

    *app.world_mut().get_mut::<MovementIntent>(released).unwrap() = MovementIntent::default();
    *app.world_mut().get_mut::<MovementIntent>(braking).unwrap() =
        MovementIntent::new(DVec3::NEG_Z);

    advance(&mut app, 1);

    assert!(velocity(&app, released).z > 0.0);
    assert!(velocity(&app, braking).z < velocity(&app, released).z);

    advance(&mut app, 240);

    assert!(velocity(&app, released).z.abs() < 0.02);
    assert!((velocity(&app, braking).z + 2.0).abs() < 0.02);
}

#[test]
fn no_ground_support_means_no_drive_or_ground_resistance() {
    let force = super::movement_force(
        MovementIntent::new(DVec3::X),
        MovementSpeed::new(2.0),
        DVec3::new(0.0, -4.0, 1.0),
        75.0,
        false,
        1.0 / 60.0,
    );

    assert_eq!(force, DVec3::ZERO);
}

#[test]
fn opposing_input_brakes_to_zero_before_reversing() {
    let intent = MovementIntent::new(DVec3::NEG_X);
    let speed = MovementSpeed::new(2.0);
    let velocity = DVec3::X * 0.01;
    let seconds = 1.0 / 60.0;

    let force = super::movement_force(intent, speed, velocity, 75.0, true, seconds);
    let stopped = velocity + force / 75.0 * seconds;

    assert!(stopped.length() < 1e-12);

    let next_force = super::movement_force(intent, speed, DVec3::ZERO, 75.0, true, seconds);

    assert!(next_force.x < 0.0);
}
