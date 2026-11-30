//! Camera behavior tests. No renderer, native window, or real-time waiting.

use std::time::Duration;

use bevy::{
    input::touch::TouchPhase,
    time::{TimePlugin, TimeUpdateStrategy, Virtual},
};

use super::*;

fn assert_close(actual: f32, expected: f32) {
    let tolerance = 0.00001;
    assert!(
        (actual - expected).abs() <= tolerance,
        "expected {expected}, got {actual}"
    );
}

fn orbit(zoom: f32, target_zoom: f32) -> OrbitCamera {
    OrbitCamera {
        focus: CAMERA_FOCUS_METRES,
        yaw_radians: INITIAL_YAW_DEGREES.to_radians(),
        zoom,
        target_zoom,
    }
}

/// Supply input resources directly, while letting Bevy's TimePlugin drive time.
/// The Window here is only ECS data: WindowPlugin and rendering are never added.
fn camera_app(frame_duration: Duration) -> (App, Entity, Entity) {
    let mut app = App::new();
    app.add_plugins(TimePlugin)
        .init_resource::<ButtonInput<MouseButton>>()
        .init_resource::<AccumulatedMouseMotion>()
        .add_message::<MouseWheel>()
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::ZERO))
        .add_systems(Update, (control_camera, update_camera_transform).chain());

    // Time<Real> initializes its first timestamp on the first update.
    app.update();
    app.insert_resource(TimeUpdateStrategy::ManualDuration(frame_duration));

    let mut window = Window {
        focused: true,
        ..default()
    };
    window.set_cursor_position(Some(Vec2::new(100.0, 100.0)));
    let window_entity = app.world_mut().spawn((window, PrimaryWindow)).id();

    let camera = orbit(INITIAL_ZOOM, INITIAL_ZOOM);
    let transform = camera.transform();
    let camera_entity = app.world_mut().spawn((camera, transform)).id();

    (app, camera_entity, window_entity)
}

fn state(app: &App, camera: Entity) -> &OrbitCamera {
    app.world().get::<OrbitCamera>(camera).unwrap()
}

fn scroll(app: &mut App, window: Entity, unit: MouseScrollUnit, amount: f32) {
    app.world_mut().write_message(MouseWheel {
        unit,
        x: 0.0,
        y: amount,
        window,
        phase: TouchPhase::Moved,
    });
}

fn mouse_motion(app: &mut App, delta: Vec2) {
    app.world_mut()
        .resource_mut::<AccumulatedMouseMotion>()
        .delta = delta;
}

fn step(app: &mut App) {
    app.update();
    // InputPlugin normally resets accumulated movement each frame.
    // This harness supplies that resource directly, so reset it here.
    mouse_motion(app, Vec2::ZERO);
}

#[test]
fn zoom_covers_half_the_remaining_gap_per_half_life() {
    let mut camera = orbit(ZOOM_MAX, ZOOM_MIN);

    camera.advance_zoom(0.0);
    assert_eq!(camera.zoom, ZOOM_MAX);

    camera.advance_zoom(ZOOM_HALF_LIFE_SECONDS);
    assert_close(camera.zoom, 0.5);

    camera.advance_zoom(ZOOM_HALF_LIFE_SECONDS);
    assert_close(camera.zoom, 0.25);
}

#[test]
fn zoom_response_is_consistent_across_frame_rates() {
    // Half a second, split into the frame counts for 30, 60, and 144 FPS.
    let elapsed_seconds = 0.5;
    let mut reference = orbit(ZOOM_MAX, ZOOM_MIN);
    reference.advance_zoom(elapsed_seconds);

    for frame_count in [15, 30, 72] {
        let mut camera = orbit(ZOOM_MAX, ZOOM_MIN);
        for _ in 0..frame_count {
            camera.advance_zoom(elapsed_seconds / frame_count as f32);
        }
        assert_close(camera.zoom, reference.zoom);
    }
}

#[test]
fn zoom_approaches_both_limits_without_overshooting_and_settles_exactly() {
    for (start, target) in [(ZOOM_MIN, ZOOM_MAX), (ZOOM_MAX, ZOOM_MIN)] {
        let mut camera = orbit(start, target);
        let mut previous = start;

        for _ in 0..30 {
            camera.advance_zoom(ZOOM_HALF_LIFE_SECONDS);

            assert!((ZOOM_MIN..=ZOOM_MAX).contains(&camera.zoom));
            assert!(
                (camera.zoom - target).abs() <= (previous - target).abs(),
                "zoom moved away from its target"
            );
            previous = camera.zoom;
        }

        assert_eq!(camera.zoom, target);
    }
}

#[test]
fn displayed_zoom_controls_distance_and_tilt_while_orbit_keeps_focus() {
    for (zoom, expected_distance, expected_elevation) in [
        (ZOOM_MIN, NEAR_DISTANCE_METRES, NEAR_ELEVATION_DEGREES),
        (ZOOM_MAX, FAR_DISTANCE_METRES, FAR_ELEVATION_DEGREES),
    ] {
        for yaw in [0.0, TAU / 4.0, TAU * 0.7] {
            // Set the requested zoom to the opposite endpoint: rendering must
            // use the displayed zoom rather than jump ahead to the request.
            let mut camera = orbit(zoom, ZOOM_MAX - zoom);
            camera.focus = Vec3::new(7.0, 2.0, -3.0);
            camera.yaw_radians = yaw;

            let transform = camera.transform();
            let offset = transform.translation - camera.focus;
            let elevation = offset.y.atan2(offset.x.hypot(offset.z)).to_degrees();
            let forward = transform.rotation * Vec3::NEG_Z;
            let direction_to_focus = -offset.normalize();

            assert_close(offset.length(), expected_distance);
            assert_close(elevation, expected_elevation);
            assert_close(forward.dot(direction_to_focus), 1.0);
            assert!(transform.translation.y > camera.focus.y);
        }
    }
}

#[test]
fn wheel_input_starts_a_transition_that_continues_without_more_input() {
    let (mut app, camera, window) = camera_app(Duration::from_secs_f64(1.0 / 60.0));
    scroll(&mut app, window, MouseScrollUnit::Line, 1.0);
    step(&mut app);

    let target = INITIAL_ZOOM - ZOOM_PER_SCROLL_LINE;
    let first_zoom = state(&app, camera).zoom;
    assert_close(state(&app, camera).target_zoom, target);
    assert!(first_zoom > target && first_zoom < INITIAL_ZOOM);

    step(&mut app);
    assert!(state(&app, camera).zoom < first_zoom);
    assert!(state(&app, camera).zoom > target);

    for _ in 0..120 {
        step(&mut app);
    }

    assert_eq!(state(&app, camera).zoom, target);
    let transform = app.world().get::<Transform>(camera).unwrap();
    let expected = state(&app, camera).transform();
    assert!(transform.translation.distance(expected.translation) < 0.00001);
}

#[test]
fn pixel_and_line_scrolling_accumulate_on_the_requested_zoom() {
    let (mut app, camera, window) = camera_app(Duration::from_secs_f64(1.0 / 60.0));

    scroll(&mut app, window, MouseScrollUnit::Line, 1.0);
    scroll(
        &mut app,
        window,
        MouseScrollUnit::Pixel,
        SCROLL_PIXELS_PER_LINE,
    );
    step(&mut app);

    assert_close(
        state(&app, camera).target_zoom,
        INITIAL_ZOOM - 2.0 * ZOOM_PER_SCROLL_LINE,
    );

    // More input during a transition must extend the request, rather than
    // restart from the still-catching-up displayed zoom.
    scroll(&mut app, window, MouseScrollUnit::Line, 1.0);
    step(&mut app);

    assert_close(
        state(&app, camera).target_zoom,
        INITIAL_ZOOM - 3.0 * ZOOM_PER_SCROLL_LINE,
    );
    assert!(state(&app, camera).zoom > state(&app, camera).target_zoom);
}

#[test]
fn extreme_scrolling_clamps_zoom_at_both_limits() {
    let (mut app, camera, window) = camera_app(Duration::from_secs_f64(1.0 / 60.0));

    for (scroll_amount, expected_target) in [(10_000.0, ZOOM_MIN), (-10_000.0, ZOOM_MAX)] {
        scroll(&mut app, window, MouseScrollUnit::Line, scroll_amount);
        step(&mut app);

        assert_eq!(state(&app, camera).target_zoom, expected_target);
        assert!((ZOOM_MIN..=ZOOM_MAX).contains(&state(&app, camera).zoom));
    }
}

#[test]
fn orbit_requires_right_drag_and_is_independent_of_frame_duration() {
    let mut observed_yaws = Vec::new();

    for frame_seconds in [1.0 / 30.0, 1.0 / 144.0] {
        let (mut app, camera, _) = camera_app(Duration::from_secs_f64(frame_seconds));
        let initial_yaw = state(&app, camera).yaw_radians;

        mouse_motion(&mut app, Vec2::new(40.0, 200.0));
        step(&mut app);
        assert_eq!(state(&app, camera).yaw_radians, initial_yaw);

        app.world_mut()
            .resource_mut::<ButtonInput<MouseButton>>()
            .press(MouseButton::Right);
        mouse_motion(&mut app, Vec2::new(40.0, 200.0));
        step(&mut app);

        let yaw = state(&app, camera).yaw_radians;
        let expected = (initial_yaw - 40.0 * ORBIT_DEGREES_PER_PIXEL.to_radians()).rem_euclid(TAU);
        assert_close(yaw, expected);
        assert_eq!(state(&app, camera).zoom, INITIAL_ZOOM);
        observed_yaws.push(yaw);
    }

    assert_close(observed_yaws[0], observed_yaws[1]);
}

#[test]
fn input_is_discarded_while_unfocused_or_cursor_is_outside() {
    for unfocused in [true, false] {
        let (mut app, camera, window) = camera_app(Duration::from_secs_f64(1.0 / 60.0));
        let initial_yaw = state(&app, camera).yaw_radians;

        {
            let mut window_data = app.world_mut().get_mut::<Window>(window).unwrap();
            if unfocused {
                window_data.focused = false;
            } else {
                window_data.set_cursor_position(None);
            }
        }

        app.world_mut()
            .resource_mut::<ButtonInput<MouseButton>>()
            .press(MouseButton::Right);
        scroll(&mut app, window, MouseScrollUnit::Line, 2.0);
        mouse_motion(&mut app, Vec2::new(40.0, 0.0));
        step(&mut app);

        assert_eq!(state(&app, camera).target_zoom, INITIAL_ZOOM);
        assert_eq!(state(&app, camera).yaw_radians, initial_yaw);

        {
            let mut window_data = app.world_mut().get_mut::<Window>(window).unwrap();
            window_data.focused = true;
            window_data.set_cursor_position(Some(Vec2::new(100.0, 100.0)));
        }
        step(&mut app);

        assert_eq!(state(&app, camera).target_zoom, INITIAL_ZOOM);
        assert_eq!(state(&app, camera).yaw_radians, initial_yaw);
    }
}

#[test]
fn camera_zoom_keeps_advancing_when_virtual_game_time_is_paused() {
    let (mut app, camera, window) = camera_app(Duration::from_secs_f64(1.0 / 60.0));
    app.world_mut().resource_mut::<Time<Virtual>>().pause();
    scroll(&mut app, window, MouseScrollUnit::Line, 1.0);

    step(&mut app);
    let first_zoom = state(&app, camera).zoom;
    step(&mut app);

    assert!(first_zoom < INITIAL_ZOOM);
    assert!(state(&app, camera).zoom < first_zoom);
    assert_eq!(
        app.world().resource::<Time<Virtual>>().delta(),
        Duration::ZERO
    );
}
