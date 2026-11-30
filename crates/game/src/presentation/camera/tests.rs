//! Camera behavior tests. No renderer, native window, or real-time waiting.

use std::{f32::consts::TAU, time::Duration};

use bevy::{
    input::{
        mouse::{AccumulatedMouseMotion, MouseScrollUnit, MouseWheel},
        touch::TouchPhase,
    },
    prelude::*,
    time::{TimePlugin, TimeUpdateStrategy, Virtual},
    window::{CursorGrabMode, CursorOptions, PrimaryWindow},
};

use super::{CameraPlugin, components::*, settings::*, systems::*};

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
    app.add_plugins((TimePlugin, CameraPlugin))
        .init_resource::<ButtonInput<MouseButton>>()
        .init_resource::<AccumulatedMouseMotion>()
        .add_message::<MouseWheel>()
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::ZERO));
    let mut window = Window {
        focused: true,
        ..default()
    };
    window.set_cursor_position(Some(Vec2::new(100.0, 100.0)));
    let window_entity = app.world_mut().spawn((window, PrimaryWindow)).id();
    // Run the actual feature's startup and initialize its clocks.
    app.update();
    app.insert_resource(TimeUpdateStrategy::ManualDuration(frame_duration));
    let camera_entity = {
        let world = app.world_mut();
        let mut cameras = world.query_filtered::<Entity, With<OrbitCamera>>();
        cameras.single(world).unwrap()
    };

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

    advance_zoom(&mut camera, 0.0);
    assert_eq!(camera.zoom, ZOOM_MAX);

    advance_zoom(&mut camera, ZOOM_HALF_LIFE_SECONDS);
    assert_close(camera.zoom, 0.5);

    advance_zoom(&mut camera, ZOOM_HALF_LIFE_SECONDS);
    assert_close(camera.zoom, 0.25);
}

#[test]
fn zoom_response_is_consistent_across_frame_rates() {
    // Half a second, split into the frame counts for 30, 60, and 144 FPS.
    let elapsed_seconds = 0.5;
    let mut reference = orbit(ZOOM_MAX, ZOOM_MIN);
    advance_zoom(&mut reference, elapsed_seconds);

    for frame_count in [15, 30, 72] {
        let mut camera = orbit(ZOOM_MAX, ZOOM_MIN);
        for _ in 0..frame_count {
            advance_zoom(&mut camera, elapsed_seconds / frame_count as f32);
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
            advance_zoom(&mut camera, ZOOM_HALF_LIFE_SECONDS);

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

            let transform = camera_transform(&camera);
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
    let expected = camera_transform(state(&app, camera));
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
fn reversing_scroll_moves_toward_the_new_request_without_snapping() {
    for initial_scroll in [-1.0, 1.0] {
        let (mut app, camera, window) = camera_app(Duration::from_secs_f64(1.0 / 60.0));
        // Start midway so neither direction is affected by an endpoint.
        *app.world_mut().get_mut::<OrbitCamera>(camera).unwrap() = orbit(0.5, 0.5);

        scroll(&mut app, window, MouseScrollUnit::Line, initial_scroll);
        step(&mut app);

        let before_reversal = state(&app, camera).zoom;
        let previous_target = state(&app, camera).target_zoom;
        assert!((previous_target - before_reversal) * initial_scroll < 0.0);

        scroll(&mut app, window, MouseScrollUnit::Line, -initial_scroll);
        step(&mut app);

        let new_zoom_change = initial_scroll * ZOOM_PER_SCROLL_LINE;
        let after_reversal = state(&app, camera);
        assert_close(
            after_reversal.target_zoom,
            before_reversal + new_zoom_change,
        );
        assert!(
            (after_reversal.zoom - before_reversal) * new_zoom_change > 0.0,
            "displayed zoom should reverse on the next update"
        );
        assert!(
            (after_reversal.zoom - before_reversal).abs() < new_zoom_change.abs(),
            "reversing should preserve smoothing rather than snap to the target"
        );
    }
}

#[test]
fn scrolling_past_a_limit_does_not_delay_a_later_inward_request() {
    for (limit, outward_scroll) in [(ZOOM_MIN, 1.0), (ZOOM_MAX, -1.0)] {
        let (mut app, camera, window) = camera_app(Duration::from_secs_f64(1.0 / 60.0));
        *app.world_mut().get_mut::<OrbitCamera>(camera).unwrap() = orbit(limit, limit);

        // Excess input at a limit must not build up a backlog to unwind.
        for _ in 0..5 {
            scroll(
                &mut app,
                window,
                MouseScrollUnit::Line,
                outward_scroll * 100.0,
            );
            step(&mut app);
            assert_eq!(state(&app, camera).target_zoom, limit);
            assert_eq!(state(&app, camera).zoom, limit);
        }

        scroll(&mut app, window, MouseScrollUnit::Line, -outward_scroll);
        step(&mut app);

        let inward_change = outward_scroll * ZOOM_PER_SCROLL_LINE;
        assert_close(state(&app, camera).target_zoom, limit + inward_change);
        assert!(
            (state(&app, camera).zoom - limit) * inward_change > 0.0,
            "one inward request should move away from the limit immediately"
        );
    }
}

#[test]
fn opposing_events_in_one_frame_leave_the_pending_request_unchanged() {
    let (mut app, camera, window) = camera_app(Duration::from_secs_f64(1.0 / 60.0));
    scroll(&mut app, window, MouseScrollUnit::Line, 1.0);
    step(&mut app);

    let previous_target = state(&app, camera).target_zoom;
    let previous_zoom = state(&app, camera).zoom;

    scroll(&mut app, window, MouseScrollUnit::Line, 2.0);
    scroll(&mut app, window, MouseScrollUnit::Line, -2.0);
    step(&mut app);

    assert_eq!(state(&app, camera).target_zoom, previous_target);
    assert!(state(&app, camera).zoom < previous_zoom);
    assert!(state(&app, camera).zoom > previous_target);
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
fn input_is_discarded_while_cursor_is_outside() {
    let (mut app, camera, window) = camera_app(Duration::from_secs_f64(1.0 / 60.0));
    let initial_yaw = state(&app, camera).yaw_radians;

    app.world_mut()
        .get_mut::<Window>(window)
        .unwrap()
        .set_cursor_position(None);
    app.world_mut()
        .resource_mut::<ButtonInput<MouseButton>>()
        .press(MouseButton::Right);
    scroll(&mut app, window, MouseScrollUnit::Line, 2.0);
    mouse_motion(&mut app, Vec2::new(40.0, 0.0));
    step(&mut app);

    assert_eq!(state(&app, camera).target_zoom, INITIAL_ZOOM);
    assert_eq!(state(&app, camera).yaw_radians, initial_yaw);

    app.world_mut()
        .get_mut::<Window>(window)
        .unwrap()
        .set_cursor_position(Some(Vec2::new(100.0, 100.0)));
    step(&mut app);

    assert_eq!(state(&app, camera).target_zoom, INITIAL_ZOOM);
    assert_eq!(state(&app, camera).yaw_radians, initial_yaw);
}

#[test]
fn unfocused_window_accepts_hover_zoom_but_not_right_drag_rotation() {
    let (mut app, camera, window) = camera_app(Duration::from_secs_f64(1.0 / 60.0));
    let initial_yaw = state(&app, camera).yaw_radians;
    app.world_mut().get_mut::<Window>(window).unwrap().focused = false;
    app.world_mut()
        .resource_mut::<ButtonInput<MouseButton>>()
        .press(MouseButton::Right);

    scroll(&mut app, window, MouseScrollUnit::Line, 1.0);
    mouse_motion(&mut app, Vec2::new(40.0, 0.0));
    step(&mut app);

    let target = INITIAL_ZOOM - ZOOM_PER_SCROLL_LINE;
    assert_close(state(&app, camera).target_zoom, target);
    assert!(state(&app, camera).zoom < INITIAL_ZOOM);
    assert_eq!(state(&app, camera).yaw_radians, initial_yaw);

    app.world_mut().get_mut::<Window>(window).unwrap().focused = true;
    step(&mut app);

    // Neither the consumed wheel event nor the old mouse motion is replayed.
    assert_close(state(&app, camera).target_zoom, target);
    assert_eq!(state(&app, camera).yaw_radians, initial_yaw);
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

const FRAME_SECONDS: f32 = 1.0 / 60.0;

fn drag_camera_fast(app: &mut App) {
    app.world_mut()
        .resource_mut::<ButtonInput<MouseButton>>()
        .press(MouseButton::Right);
    for _ in 0..6 {
        mouse_motion(app, Vec2::new(40.0, 0.0));
        step(app);
    }
}

#[test]
fn releasing_a_fast_drag_unlocks_the_cursor_while_the_camera_coasts() {
    let (mut app, camera, window) = camera_app(Duration::from_secs_f32(FRAME_SECONDS));
    drag_camera_fast(&mut app);
    assert_eq!(
        app.world().get::<CursorOptions>(window).unwrap().grab_mode,
        CursorGrabMode::Locked
    );

    let previous_yaw = state(&app, camera).yaw_radians;
    app.world_mut()
        .resource_mut::<ButtonInput<MouseButton>>()
        .release(MouseButton::Right);
    step(&mut app);

    assert_eq!(
        app.world().get::<CursorOptions>(window).unwrap().grab_mode,
        CursorGrabMode::None
    );
    assert_ne!(state(&app, camera).yaw_radians, previous_yaw);
    assert!(
        app.world()
            .get::<RotationInertia>(camera)
            .unwrap()
            .angular_velocity
            < 0.0
    );
}

#[test]
fn stopping_the_mouse_before_release_keeps_the_camera_still() {
    let (mut app, camera, window) = camera_app(Duration::from_secs_f32(FRAME_SECONDS));
    drag_camera_fast(&mut app);
    for _ in 0..6 {
        step(&mut app);
    }

    let previous_yaw = state(&app, camera).yaw_radians;
    app.world_mut()
        .resource_mut::<ButtonInput<MouseButton>>()
        .release(MouseButton::Right);
    step(&mut app);
    step(&mut app);

    assert_eq!(state(&app, camera).yaw_radians, previous_yaw);
    assert_eq!(
        app.world().get::<CursorOptions>(window).unwrap().grab_mode,
        CursorGrabMode::None
    );
}

#[test]
fn a_new_right_press_catches_the_camera_without_mouse_motion() {
    let (mut app, camera, window) = camera_app(Duration::from_secs_f32(FRAME_SECONDS));
    drag_camera_fast(&mut app);
    app.world_mut()
        .resource_mut::<ButtonInput<MouseButton>>()
        .release(MouseButton::Right);
    step(&mut app);

    let previous_yaw = state(&app, camera).yaw_radians;
    app.world_mut()
        .resource_mut::<ButtonInput<MouseButton>>()
        .press(MouseButton::Right);
    step(&mut app);

    assert_eq!(state(&app, camera).yaw_radians, previous_yaw);
    assert_eq!(
        app.world()
            .get::<RotationInertia>(camera)
            .unwrap()
            .angular_velocity,
        0.0
    );
    assert_eq!(
        app.world().get::<CursorOptions>(window).unwrap().grab_mode,
        CursorGrabMode::Locked
    );
}

#[test]
fn focus_loss_unlocks_the_cursor_and_cancels_drag_or_coast() {
    for already_coasting in [false, true] {
        let (mut app, camera, window) = camera_app(Duration::from_secs_f32(FRAME_SECONDS));
        drag_camera_fast(&mut app);
        if already_coasting {
            app.world_mut()
                .resource_mut::<ButtonInput<MouseButton>>()
                .release(MouseButton::Right);
            step(&mut app);
        }

        let previous_yaw = state(&app, camera).yaw_radians;
        app.world_mut().get_mut::<Window>(window).unwrap().focused = false;
        step(&mut app);

        assert_eq!(state(&app, camera).yaw_radians, previous_yaw);
        assert_eq!(
            app.world()
                .get::<RotationInertia>(camera)
                .unwrap()
                .angular_velocity,
            0.0
        );
        assert_eq!(
            app.world().get::<CursorOptions>(window).unwrap().grab_mode,
            CursorGrabMode::None
        );

        app.world_mut()
            .resource_mut::<ButtonInput<MouseButton>>()
            .release(MouseButton::Right);
        app.world_mut().get_mut::<Window>(window).unwrap().focused = true;
        step(&mut app);
        assert_eq!(state(&app, camera).yaw_radians, previous_yaw);
    }
}

fn drag_at(inertia: &mut RotationInertia, speed_degrees: f32, frames: usize) {
    let delta = speed_degrees.to_radians() * FRAME_SECONDS;
    for _ in 0..frames {
        advance_rotation(inertia, true, delta, FRAME_SECONDS);
    }
}

#[test]
fn dragging_follows_input_directly() {
    let mut inertia = RotationInertia::default();
    let delta = 12.0_f32.to_radians();
    assert_eq!(
        advance_rotation(&mut inertia, true, delta, FRAME_SECONDS),
        delta
    );
}

#[test]
fn fast_release_coasts_in_either_direction_and_eventually_stops() {
    for direction in [-1.0, 1.0] {
        let mut inertia = RotationInertia::default();
        drag_at(&mut inertia, direction * 120.0, 6);

        let mut previous = advance_rotation(&mut inertia, false, 0.0, FRAME_SECONDS);
        assert!(previous * direction > 0.0);

        for _ in 0..240 {
            let next = advance_rotation(&mut inertia, false, 0.0, FRAME_SECONDS);
            assert!(next * direction >= 0.0);
            assert!(next.abs() <= previous.abs());
            previous = next;
        }
        assert_eq!(previous, 0.0);
        assert_eq!(inertia.angular_velocity, 0.0);
    }
}

#[test]
fn slow_release_does_not_launch_a_coast() {
    let mut inertia = RotationInertia::default();
    drag_at(&mut inertia, COAST_LAUNCH_SPEED_DEGREES_PER_SECOND / 2.0, 6);
    assert_eq!(
        advance_rotation(&mut inertia, false, 0.0, FRAME_SECONDS),
        0.0
    );
}

#[test]
fn stopping_before_release_discards_the_earlier_fast_motion() {
    let mut inertia = RotationInertia::default();
    drag_at(&mut inertia, 120.0, 6);
    drag_at(&mut inertia, 0.0, 6);
    assert_eq!(
        advance_rotation(&mut inertia, false, 0.0, FRAME_SECONDS),
        0.0
    );
}

#[test]
fn a_tiny_movement_on_release_after_stopping_does_not_launch_a_coast() {
    let mut inertia = RotationInertia::default();
    drag_at(&mut inertia, 120.0, 6);
    drag_at(&mut inertia, 0.0, 6);

    let slight_movement = 0.1_f32.to_radians();
    assert_eq!(
        advance_rotation(&mut inertia, false, slight_movement, FRAME_SECONDS),
        0.0
    );
}

#[test]
fn pressing_again_catches_an_existing_coast() {
    let mut inertia = RotationInertia::default();
    drag_at(&mut inertia, 120.0, 6);
    assert!(advance_rotation(&mut inertia, false, 0.0, FRAME_SECONDS) > 0.0);

    assert_eq!(
        advance_rotation(&mut inertia, true, 0.0, FRAME_SECONDS),
        0.0
    );
    assert_eq!(inertia.angular_velocity, 0.0);
    assert_eq!(
        advance_rotation(&mut inertia, false, 0.0, FRAME_SECONDS),
        0.0
    );
}

#[test]
fn coast_distance_is_consistent_across_frame_rates_including_final_stop() {
    let mut distances = Vec::new();
    // Two seconds as one update, or as 30, 60, and 144 FPS updates.
    for frames in [1, 60, 120, 288] {
        let mut inertia = RotationInertia {
            angular_velocity: 120.0_f32.to_radians(),
            ..Default::default()
        };
        let mut distance = 0.0;
        for _ in 0..frames {
            distance += advance_rotation(&mut inertia, false, 0.0, 2.0 / frames as f32);
        }
        assert_eq!(inertia.angular_velocity, 0.0);
        distances.push(distance);
    }

    for distance in &distances[1..] {
        assert!((distance - distances[0]).abs() < 0.00001);
    }
}

#[test]
fn cancellation_discards_both_coasting_and_drag_history() {
    let mut inertia = RotationInertia::default();
    drag_at(&mut inertia, 120.0, 6);
    cancel_rotation(&mut inertia);
    assert_eq!(
        advance_rotation(&mut inertia, false, 0.0, FRAME_SECONDS),
        0.0
    );

    drag_at(&mut inertia, 120.0, 6);
    assert!(advance_rotation(&mut inertia, false, 0.0, FRAME_SECONDS) > 0.0);
    cancel_rotation(&mut inertia);
    assert_eq!(
        advance_rotation(&mut inertia, false, 0.0, FRAME_SECONDS),
        0.0
    );
}
