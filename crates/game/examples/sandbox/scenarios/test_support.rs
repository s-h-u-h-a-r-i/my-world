use bevy::prelude::*;

use super::preview::BodyView;
use crate::app::REPLAY_SHORTCUT;

pub(super) fn test_app(scenario: impl Plugin) -> App {
    let mut app = App::new();
    app.init_resource::<Assets<Mesh>>()
        .init_resource::<Assets<StandardMaterial>>()
        .init_resource::<ButtonInput<KeyCode>>()
        .add_plugins(scenario);
    app.update();
    app
}

pub(super) fn tick(app: &mut App, count: usize) {
    let world = app.world_mut();
    for _ in 0..count {
        let mut time = world.resource_mut::<Time<Fixed>>();
        let interval = time.timestep();
        time.advance_by(interval);
        world.run_schedule(FixedUpdate);
    }
    app.update();
}

pub(super) fn press_replay(app: &mut App) {
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(REPLAY_SHORTCUT.0);
    app.update();
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .reset_all();
}

pub(super) fn visible_positions(app: &mut App) -> [Vec3; 2] {
    let world = app.world_mut();
    let mut query = world.query::<(&BodyView, &Mesh3d, &Transform)>();
    let mut positions = [None; 2];
    for (view, _, transform) in query.iter(world) {
        assert!(
            positions[view.0 as usize]
                .replace(transform.translation)
                .is_none()
        );
    }
    positions.map(|position| position.expect("each participant must have a mesh"))
}
