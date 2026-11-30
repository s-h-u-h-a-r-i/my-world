//! Input handling, camera calculations, and per-frame updates.

use super::{
    components::{OrbitCamera, RotationInertia},
    settings::*,
};
use bevy::{
    input::mouse::{AccumulatedMouseMotion, MouseScrollUnit, MouseWheel},
    prelude::*,
    time::Real,
    window::{CursorGrabMode, CursorOptions, PrimaryWindow},
};
use std::f32::consts::{LN_2, TAU};

pub(super) fn spawn_camera(mut commands: Commands) {
    let orbit = OrbitCamera {
        focus: CAMERA_FOCUS_METRES,
        yaw_radians: INITIAL_YAW_DEGREES.to_radians(),
        zoom: INITIAL_ZOOM,
        target_zoom: INITIAL_ZOOM,
    };

    let transform = camera_transform(&orbit);

    commands.spawn((
        Name::new("Main Camera"),
        Camera3d::default(),
        orbit,
        transform,
    ));
}

pub(super) fn control_camera(
    time: Res<Time<Real>>,
    buttons: Res<ButtonInput<MouseButton>>,
    mouse_motion: Res<AccumulatedMouseMotion>,
    mut mouse_wheel: MessageReader<MouseWheel>,
    mut windows: Query<(&Window, &mut CursorOptions), With<PrimaryWindow>>,
    mut cameras: Query<(&mut OrbitCamera, &mut RotationInertia)>,
) {
    let scroll_lines: f32 = mouse_wheel
        .read()
        .map(|event| match event.unit {
            MouseScrollUnit::Line => event.y,
            MouseScrollUnit::Pixel => event.y / SCROLL_PIXELS_PER_LINE,
        })
        .sum();

    let Ok((window, mut cursor)) = windows.single_mut() else {
        return;
    };

    let rotating =
        window.focused && window.cursor_position().is_some() && buttons.pressed(MouseButton::Right);

    cursor.grab_mode = if rotating {
        CursorGrabMode::Locked
    } else {
        CursorGrabMode::None
    };

    let zoom_change = -scroll_lines * ZOOM_PER_SCROLL_LINE;
    let drag_radians = -mouse_motion.delta.x * ORBIT_DEGREES_PER_PIXEL.to_radians();

    for (mut camera, mut inertia) in &mut cameras {
        if window.focused {
            let rotation =
                advance_rotation(&mut inertia, rotating, drag_radians, time.delta_secs());
            camera.yaw_radians = (camera.yaw_radians + rotation).rem_euclid(TAU);
        } else {
            cancel_rotation(&mut inertia);
        }

        if window.cursor_position().is_some() {
            request_zoom(&mut camera, zoom_change);
        }
    }
}

pub(super) fn update_camera_transform(
    time: Res<Time<Real>>,
    mut cameras: Query<(&mut OrbitCamera, &mut Transform)>,
) {
    for (mut orbit, mut transform) in &mut cameras {
        advance_zoom(&mut orbit, time.delta_secs());
        *transform = camera_transform(&orbit);
    }
}

pub(super) fn request_zoom(camera: &mut OrbitCamera, zoom_change: f32) {
    let pending_change = camera.target_zoom - camera.zoom;

    if zoom_change * pending_change < 0.0 {
        camera.target_zoom = camera.zoom
    }

    camera.target_zoom = (camera.target_zoom + zoom_change).clamp(ZOOM_MIN, ZOOM_MAX);
}

pub(super) fn advance_zoom(camera: &mut OrbitCamera, elapsed_seconds: f32) {
    let remaining_fraction = 0.5_f32.powf(elapsed_seconds / ZOOM_HALF_LIFE_SECONDS);

    camera.zoom = camera.target_zoom + (camera.zoom - camera.target_zoom) * remaining_fraction;

    if (camera.zoom - camera.target_zoom).abs() <= ZOOM_SETTLE_THRESHOLD {
        camera.zoom = camera.target_zoom;
    }
}

pub(super) fn camera_transform(camera: &OrbitCamera) -> Transform {
    let distance =
        NEAR_DISTANCE_METRES + (FAR_DISTANCE_METRES - NEAR_DISTANCE_METRES) * camera.zoom;
    let elevation_degrees =
        NEAR_ELEVATION_DEGREES + (FAR_ELEVATION_DEGREES - NEAR_ELEVATION_DEGREES) * camera.zoom;

    let elevation_radians = elevation_degrees.to_radians();

    let horizontal_distance = distance * elevation_radians.cos();
    let height = distance * elevation_radians.sin();

    let offset = Vec3::new(
        horizontal_distance * camera.yaw_radians.sin(),
        height,
        horizontal_distance * camera.yaw_radians.cos(),
    );

    Transform::from_translation(camera.focus + offset).looking_at(camera.focus, Vec3::Y)
}

pub(super) fn advance_rotation(
    inertia: &mut RotationInertia,
    dragging: bool,
    drag_radians: f32,
    elapsed_seconds: f32,
) -> f32 {
    if dragging {
        if !inertia.dragging {
            cancel_rotation(inertia);
        }
        inertia.dragging = true;
        record_sample(inertia, drag_radians, elapsed_seconds);
        return drag_radians;
    }

    if inertia.dragging {
        record_sample(inertia, drag_radians, elapsed_seconds);
        let velocity = if inertia.sampled_seconds > 0.0 {
            inertia.samples.iter().map(|sample| sample.1).sum::<f32>() / inertia.sampled_seconds
        } else {
            0.0
        };

        cancel_rotation(inertia);
        if velocity.abs() >= COAST_LAUNCH_SPEED_DEGREES_PER_SECOND.to_radians() {
            inertia.angular_velocity = velocity;
        }
    }

    advance_coast(inertia, elapsed_seconds)
}

pub(super) fn cancel_rotation(inertia: &mut RotationInertia) {
    inertia.dragging = false;
    inertia.samples.clear();
    inertia.sampled_seconds = 0.0;
    inertia.angular_velocity = 0.0;
}

fn record_sample(inertia: &mut RotationInertia, radians: f32, seconds: f32) {
    if seconds <= 0.0 {
        return;
    }

    inertia.samples.push_back((seconds, radians));
    inertia.sampled_seconds += seconds;

    while inertia.sampled_seconds > SPEED_SAMPLE_WINDOW_SECONDS {
        let excess = inertia.sampled_seconds - SPEED_SAMPLE_WINDOW_SECONDS;
        let first = inertia.samples.front_mut().unwrap();

        if first.0 <= excess {
            inertia.sampled_seconds -= first.0;
            inertia.samples.pop_front();
        } else {
            // Retain only the part of the oldest sample inside the window.
            let retained_seconds = first.0 - excess;
            first.1 *= retained_seconds / first.0;
            first.0 = retained_seconds;
            inertia.sampled_seconds = SPEED_SAMPLE_WINDOW_SECONDS;
        }
    }
}

fn advance_coast(inertia: &mut RotationInertia, elapsed_seconds: f32) -> f32 {
    let stop_speed = COAST_STOP_SPEED_DEGREES_PER_SECOND.to_radians();
    if inertia.angular_velocity.abs() <= stop_speed {
        inertia.angular_velocity = 0.0;
        return 0.0;
    }
    if elapsed_seconds <= 0.0 {
        return 0.0;
    }

    let decay_rate = LN_2 / COAST_HALF_LIFE_SECONDS;
    let seconds_until_stop = (inertia.angular_velocity.abs() / stop_speed).ln() / decay_rate;
    let moving_seconds = elapsed_seconds.min(seconds_until_stop);
    let remaining_fraction = (-decay_rate * moving_seconds).exp();

    let rotation = inertia.angular_velocity * (1.0 - remaining_fraction) / decay_rate;
    if elapsed_seconds >= seconds_until_stop {
        inertia.angular_velocity = 0.0;
    } else {
        inertia.angular_velocity *= remaining_fraction;
    }

    rotation
}
