use application::PlayerMovementRequested;
use bevy::input::mouse::AccumulatedMouseMotion;
use bevy::math::DQuat;
use bevy::prelude::*;
use bevy::window::{CursorGrabMode, CursorOptions, PrimaryWindow};
use simulation::{DVec3, MovementIntent};

use super::resources::PointerCapture;
use super::settings::MOUSE_LOOK_DEGREES_PER_PIXEL;
use crate::presentation::{CameraLookRequested, PlayerCamera};

pub(super) fn update_pointer_capture(
    keys: Res<ButtonInput<KeyCode>>,
    buttons: Res<ButtonInput<MouseButton>>,
    mut capture: ResMut<PointerCapture>,
    mut windows: Query<(&Window, &mut CursorOptions), With<PrimaryWindow>>,
) {
    let was_active = capture.active;
    capture.just_activated = false;

    let Ok((window, mut cursor)) = windows.single_mut() else {
        capture.active = false;
        return;
    };

    if !window.focused || keys.just_pressed(KeyCode::Escape) {
        capture.active = false;
    } else if buttons.just_pressed(MouseButton::Left) && window.cursor_position().is_some() {
        capture.active = true;
    }

    capture.just_activated = capture.active && !was_active;

    cursor.grab_mode = if capture.active {
        CursorGrabMode::Locked
    } else {
        CursorGrabMode::None
    };

    cursor.visible = !capture.active;
}

pub(super) fn send_look_requests(
    capture: Res<PointerCapture>,
    motion: Res<AccumulatedMouseMotion>,
    mut requests: MessageWriter<CameraLookRequested>,
) {
    if !capture.active || capture.just_activated || motion.delta == Vec2::ZERO {
        return;
    }

    let radians_per_pixel = MOUSE_LOOK_DEGREES_PER_PIXEL.to_radians();

    requests.write(CameraLookRequested::new(
        -motion.delta.x * radians_per_pixel,
        -motion.delta.y * radians_per_pixel,
    ));
}

pub(super) fn send_movement_requests(
    keys: Res<ButtonInput<KeyCode>>,
    capture: Res<PointerCapture>,
    cameras: Query<&PlayerCamera>,
    mut requests: MessageWriter<PlayerMovementRequested>,
) {
    let mut intent = MovementIntent::default();

    if capture.active
        && let Ok(camera) = cameras.single()
    {
        let mut local_direction = DVec3::ZERO;

        if keys.pressed(KeyCode::KeyW) {
            local_direction.z -= 1.0;
        }
        if keys.pressed(KeyCode::KeyS) {
            local_direction.z += 1.0;
        }
        if keys.pressed(KeyCode::KeyA) {
            local_direction.x -= 1.0;
        }
        if keys.pressed(KeyCode::KeyD) {
            local_direction.x += 1.0;
        }

        let rotation = DQuat::from_rotation_y(f64::from(camera.yaw_radians()));
        intent = MovementIntent::new(rotation * local_direction);
    };

    requests.write(PlayerMovementRequested(intent));
}
