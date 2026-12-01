use bevy_app::App;
use bevy_ecs::prelude::*;
use bevy_time::{TimePlugin, TimeUpdateStrategy};
use simulation::{
    Character, DVec3, MovementIntent, MovementSpeed, SimulationPlugin, WorldPosition,
};

use super::SessionPlugin;
use crate::{ApplicationPlugin, PlayedCharacter};

#[test]
fn session_starts_with_one_idle_played_character_without_rendering() {
    let mut app = App::new();

    app.add_plugins((
        TimePlugin,
        SimulationPlugin,
        ApplicationPlugin,
        SessionPlugin,
    ))
    .insert_resource(TimeUpdateStrategy::FixedTimesteps(0));

    app.update();

    let character = app.world().resource::<PlayedCharacter>().0;

    assert!(app.world().get::<Character>(character).is_some());
    assert!(app.world().get::<MovementSpeed>(character).is_some());

    assert_eq!(
        *app.world().get::<MovementIntent>(character).unwrap(),
        MovementIntent::default()
    );

    let start = *app.world().get::<WorldPosition>(character).unwrap();
    assert_eq!(start.coordinates(), DVec3::ZERO);

    app.insert_resource(TimeUpdateStrategy::FixedTimesteps(1));

    for _ in 0..60 {
        app.update();
    }

    assert_eq!(*app.world().get::<WorldPosition>(character).unwrap(), start);

    let world = app.world_mut();

    assert_eq!(
        world
            .query_filtered::<Entity, With<Character>>()
            .iter(world)
            .count(),
        1
    );
    assert_eq!(world.resource::<PlayedCharacter>().0, character);
}
