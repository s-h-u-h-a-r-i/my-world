use std::f32::consts::TAU;

use bevy::{
    input::mouse::{AccumulatedMouseMotion, MouseScrollUnit, MouseWheel},
    prelude::*,
    time::Real,
    window::{CursorGrabMode, CursorOptions, PrimaryWindow},
};

#[cfg(test)]
mod tests;

const CAMERA_FOCUS_METRES: Vec3 = Vec3::ZERO;

const INITIAL_YAW_DEGREES: f32 = 45.0;
const INITIAL_ZOOM: f32 = 0.75;

const ZOOM_MIN: f32 = 0.0;
const ZOOM_MAX: f32 = 1.0;
const ZOOM_HALF_LIFE_SECONDS: f32 = 0.08;
const ZOOM_SETTLE_THRESHOLD: f32 = 0.0001;

const NEAR_DISTANCE_METRES: f32 = 4.0;
const FAR_DISTANCE_METRES: f32 = 40.0;
const NEAR_ELEVATION_DEGREES: f32 = 15.0;
const FAR_ELEVATION_DEGREES: f32 = 60.0;

const ORBIT_DEGREES_PER_PIXEL: f32 = 0.25;
const ZOOM_PER_SCROLL_LINE: f32 = 0.08;
const SCROLL_PIXELS_PER_LINE: f32 = 40.0;

#[derive(Component)]
pub(super) struct OrbitCamera {
    focus: Vec3,
    yaw_radians: f32,
    zoom: f32,
    target_zoom: f32,
}

impl OrbitCamera {
    fn request_zoom(&mut self, zoom_change: f32) {
        let pending_change = self.target_zoom - self.zoom;

        if zoom_change * pending_change < 0.0 {
            self.target_zoom = self.zoom
        }

        self.target_zoom = (self.target_zoom + zoom_change).clamp(ZOOM_MIN, ZOOM_MAX);
    }

    fn advance_zoom(&mut self, elapsed_seconds: f32) {
        let remaining_fraction = 0.5_f32.powf(elapsed_seconds / ZOOM_HALF_LIFE_SECONDS);

        self.zoom = self.target_zoom + (self.zoom - self.target_zoom) * remaining_fraction;

        if (self.zoom - self.target_zoom).abs() <= ZOOM_SETTLE_THRESHOLD {
            self.zoom = self.target_zoom;
        }
    }

    fn transform(&self) -> Transform {
        let distance =
            NEAR_DISTANCE_METRES + (FAR_DISTANCE_METRES - NEAR_DISTANCE_METRES) * self.zoom;
        let elevation_degrees =
            NEAR_ELEVATION_DEGREES + (FAR_ELEVATION_DEGREES - NEAR_ELEVATION_DEGREES) * self.zoom;

        let elevation_radians = elevation_degrees.to_radians();

        let horizontal_distance = distance * elevation_radians.cos();
        let height = distance * elevation_radians.sin();

        let offset = Vec3::new(
            horizontal_distance * self.yaw_radians.sin(),
            height,
            horizontal_distance * self.yaw_radians.cos(),
        );

        Transform::from_translation(self.focus + offset).looking_at(self.focus, Vec3::Y)
    }
}

pub(super) fn spawn_camera(mut commands: Commands) {
    let orbit = OrbitCamera {
        focus: CAMERA_FOCUS_METRES,
        yaw_radians: INITIAL_YAW_DEGREES.to_radians(),
        zoom: INITIAL_ZOOM,
        target_zoom: INITIAL_ZOOM,
    };

    let transform = orbit.transform();

    commands.spawn((
        Name::new("Main Camera"),
        Camera3d::default(),
        orbit,
        transform,
    ));
}

pub(super) fn control_camera(
    buttons: Res<ButtonInput<MouseButton>>,
    mouse_motion: Res<AccumulatedMouseMotion>,
    mut mouse_wheel: MessageReader<MouseWheel>,
    mut windows: Query<(&Window, &mut CursorOptions), With<PrimaryWindow>>,
    mut cameras: Query<&mut OrbitCamera>,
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

    if window.cursor_position().is_none() {
        return;
    }

    let orbit_pixels = if rotating { mouse_motion.delta.x } else { 0.0 };

    let zoom_change = -scroll_lines * ZOOM_PER_SCROLL_LINE;

    for mut camera in &mut cameras {
        camera.yaw_radians = (camera.yaw_radians
            - orbit_pixels * ORBIT_DEGREES_PER_PIXEL.to_radians())
        .rem_euclid(TAU);

        camera.request_zoom(zoom_change);
    }
}

pub(super) fn update_camera_transform(
    time: Res<Time<Real>>,
    mut cameras: Query<(&mut OrbitCamera, &mut Transform)>,
) {
    for (mut orbit, mut transform) in &mut cameras {
        orbit.advance_zoom(time.delta_secs());
        *transform = orbit.transform();
    }
}
