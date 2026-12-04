use std::f64::consts::{FRAC_PI_2, PI};

use my_world_render::{
    ViewportSize,
    camera::{CameraPoint, PerspectiveProjection, ScreenPosition},
};

const VIEWPORT: ViewportSize = ViewportSize {
    width: 960,
    height: 600,
};

#[test]
fn projects_right_and_up_from_the_viewport_center() {
    let projection = PerspectiveProjection::new(FRAC_PI_2).unwrap();
    let point = CameraPoint {
        x: 1.0,
        y: 1.0,
        z: 5.0,
    };

    assert_position(
        projection.project_to_viewport(point, VIEWPORT).unwrap(),
        ScreenPosition { x: 540.0, y: 240.0 },
    );
}

#[test]
fn narrower_field_of_view_magnifies_the_same_point() {
    let projection = PerspectiveProjection::new(2.0 * 0.5_f64.atan()).unwrap();
    let point = CameraPoint {
        x: 1.0,
        y: 0.0,
        z: 5.0,
    };

    assert_position(
        projection.project_to_viewport(point, VIEWPORT).unwrap(),
        ScreenPosition { x: 600.0, y: 300.0 },
    );
}

#[test]
fn either_zero_dimension_makes_the_viewport_empty() {
    let projection = PerspectiveProjection::new(FRAC_PI_2).unwrap();
    let point = CameraPoint {
        x: 0.0,
        y: 0.0,
        z: 5.0,
    };

    assert!(!VIEWPORT.is_empty());
    for size in [
        ViewportSize {
            width: 0,
            ..VIEWPORT
        },
        ViewportSize {
            height: 0,
            ..VIEWPORT
        },
    ] {
        assert!(size.is_empty());
        assert_eq!(projection.project_to_viewport(point, size), None);
    }
}

#[test]
fn rejects_invalid_points_and_fields_of_view() {
    let projection = PerspectiveProjection::new(FRAC_PI_2).unwrap();
    let origin = CameraPoint {
        x: 0.0,
        y: 0.0,
        z: 0.0,
    };

    for point in [
        origin,
        CameraPoint { z: -5.0, ..origin },
        CameraPoint {
            x: f64::NAN,
            z: 5.0,
            ..origin
        },
    ] {
        assert_eq!(projection.project_to_viewport(point, VIEWPORT), None);
    }
    for angle in [0.0, -0.5, PI, f64::INFINITY, f64::NAN] {
        assert!(PerspectiveProjection::new(angle).is_none());
    }
}

fn assert_position(actual: ScreenPosition, expected: ScreenPosition) {
    let tolerance = 1e-9;
    assert!(
        (actual.x - expected.x).abs() <= tolerance && (actual.y - expected.y).abs() <= tolerance,
        "expected {expected:?}, got {actual:?}"
    );
}
