use bevy_app::App;
use bevy_ecs::prelude::Entity;
use bevy_time::{TimePlugin, TimeUpdateStrategy};

use super::{MovementEnvironment, MovementIntent, MovementResolver, MovementSpeed};
use crate::{DVec3, SimulationPlugin, WorldPosition};

const TOLERANCE_METRES: f64 = 0.000001;

fn simulation() -> App {
    let mut app = App::new();

    app.add_plugins((TimePlugin, SimulationPlugin))
        .insert_resource(TimeUpdateStrategy::FixedTimesteps(0));

    app.update();
    app.insert_resource(TimeUpdateStrategy::FixedTimesteps(1));

    app
}

fn spawn(app: &mut App, direction: DVec3, speed: f64) -> Entity {
    app.world_mut()
        .spawn((
            WorldPosition::new(DVec3::ZERO),
            MovementIntent::new(direction),
            MovementSpeed::new(speed),
        ))
        .id()
}

fn advance_one_second(app: &mut App) {
    for _ in 0..60 {
        app.update();
    }
}

fn position(app: &App, entity: Entity) -> DVec3 {
    app.world()
        .get::<WorldPosition>(entity)
        .unwrap()
        .coordinates()
}

#[test]
fn diagonal_movement_has_the_same_speed_as_axial_movement() {
    let mut app = simulation();

    let axial = spawn(&mut app, DVec3::X, 2.0);
    let diagonal = spawn(&mut app, DVec3::new(3.0, 0.0, 4.0), 2.0);

    advance_one_second(&mut app);

    assert!(position(&app, axial).distance(DVec3::new(2.0, 0.0, 0.0)) < TOLERANCE_METRES);
    assert!(position(&app, diagonal).distance(DVec3::new(1.2, 0.0, 1.6)) < TOLERANCE_METRES);
}

#[test]
fn effort_and_speed_apply_per_character_and_zero_intent_stops_movement() {
    let mut app = simulation();

    let first = spawn(&mut app, DVec3::X * 0.5, 2.0);
    let second = spawn(&mut app, DVec3::Z, 3.0);
    let stationary = spawn(&mut app, DVec3::X, 0.0);

    advance_one_second(&mut app);

    assert!(position(&app, first).distance(DVec3::X) < TOLERANCE_METRES);
    assert!(position(&app, second).distance(DVec3::Z * 3.0) < TOLERANCE_METRES);
    assert_eq!(position(&app, stationary), DVec3::ZERO);

    let stopped_at = position(&app, first);

    *app.world_mut().get_mut::<MovementIntent>(first).unwrap() = MovementIntent::default();

    advance_one_second(&mut app);

    assert_eq!(position(&app, first), stopped_at);
}

struct WallAtX(f64);

impl MovementResolver for WallAtX {
    fn resolve(&self, _character: Entity, position: WorldPosition, requested: DVec3) -> DVec3 {
        let start = position.coordinates();
        let mut end = start + requested;

        end.x = end.x.min(self.0);

        end - start
    }
}

#[test]
fn environment_can_constrain_movement_without_replacing_movement_rules() {
    let mut app = simulation();

    app.insert_resource(MovementEnvironment::new(WallAtX(0.5)));

    let character = spawn(&mut app, DVec3::X, 2.0);

    advance_one_second(&mut app);

    assert!((position(&app, character).x - 0.5).abs() < TOLERANCE_METRES);
    assert_eq!(
        app.world()
            .get::<MovementIntent>(character)
            .unwrap()
            .direction(),
        DVec3::X
    );
}
