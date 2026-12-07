//! Unit tests for button geometry, commands and contract.

use crate::commands::build_commands;
use crate::contract::ButtonInput;
use crate::shapes::{hole_centers, outline, ButtonShape, ButtonSpec};

fn base_spec() -> ButtonSpec {
    ButtonSpec {
        shape: ButtonShape::Circle,
        width: 18.0,
        length: 18.0,
        corners: 6,
        thickness: 2.0,
        hole_count: 4,
        hole_diameter: 2.5,
        hole_spacing: 4.0,
        name: "Button".to_string(),
    }
}

#[test]
fn circle_has_no_polyline_outline() {
    let spec = base_spec();
    assert!(outline(&spec).is_none());
}

#[test]
fn rectangle_outline_has_four_points() {
    let mut spec = base_spec();
    spec.shape = ButtonShape::Rectangle;
    spec.length = 24.0;
    let pts = outline(&spec).unwrap();
    assert_eq!(pts.len(), 4);
}

#[test]
fn polygon_uses_corners() {
    let mut spec = base_spec();
    spec.shape = ButtonShape::Polygon;
    spec.corners = 8;
    let pts = outline(&spec).unwrap();
    assert_eq!(pts.len(), 8);
}

#[test]
fn hole_centers_layout() {
    let mut spec = base_spec();
    spec.hole_count = 0;
    assert!(hole_centers(&spec).is_empty());
    spec.hole_count = 1;
    assert_eq!(hole_centers(&spec), vec![[0.0, 0.0]]);
    spec.hole_count = 2;
    assert_eq!(hole_centers(&spec).len(), 2);
    spec.hole_count = 4;
    assert_eq!(hole_centers(&spec).len(), 4);
}

#[test]
fn circle_commands_with_holes() {
    let spec = base_spec();
    let cmds = build_commands(&spec).unwrap();
    assert_eq!(cmds[0]["command"], "sketch.create");
    assert_eq!(cmds[1]["command"], "sketch.circle.center");
    assert_eq!(cmds[2]["command"], "sketch.finish");
    assert_eq!(cmds[3]["command"], "solid.extrude");
    // holes
    assert_eq!(cmds[4]["command"], "sketch.create");
    assert_eq!(cmds[5]["command"], "sketch.circle.center");
    assert_eq!(cmds[6]["command"], "sketch.circle.center");
    assert_eq!(cmds[7]["command"], "sketch.circle.center");
    assert_eq!(cmds[8]["command"], "sketch.circle.center");
    assert_eq!(cmds[9]["command"], "sketch.finish");
    assert_eq!(cmds[10]["command"], "solid.extrude");
    assert_eq!(cmds[10]["params"]["operation"], "cut");
    assert_eq!(cmds[10]["params"]["through_all"], true);
}

#[test]
fn rectangle_commands_use_polyline() {
    let mut spec = base_spec();
    spec.shape = ButtonShape::Rectangle;
    spec.length = 24.0;
    spec.hole_count = 0;
    let cmds = build_commands(&spec).unwrap();
    assert_eq!(cmds[1]["command"], "sketch.line");
    assert_eq!(cmds[1]["params"]["closed"], true);
    assert_eq!(cmds.len(), 4);
}

#[test]
fn validation_rejects_bad_holes() {
    let input = ButtonInput {
        shape: "circle".to_string(),
        width: 18.0,
        length: 18.0,
        corners: 6,
        thickness: 2.0,
        hole_count: 4,
        hole_diameter: 2.5,
        hole_spacing: 20.0,
        name: "Button".to_string(),
    };
    assert!(input.validate().is_err());
}

#[test]
fn validation_accepts_defaults() {
    let input = ButtonInput {
        shape: "circle".to_string(),
        width: 18.0,
        length: 18.0,
        corners: 6,
        thickness: 2.0,
        hole_count: 4,
        hole_diameter: 2.5,
        hole_spacing: 4.0,
        name: "Button".to_string(),
    };
    assert!(input.validate().is_ok());
}

#[test]
fn triangle_error_suggests_a_fitting_spacing() {
    let input = ButtonInput {
        shape: "triangle".to_string(),
        width: 18.0,
        length: 18.0,
        corners: 6,
        thickness: 2.0,
        hole_count: 4,
        hole_diameter: 2.5,
        hole_spacing: 5.0,
        name: "Button".to_string(),
    };
    let message = input.validate().unwrap_err();
    assert!(message.contains("2.4"), "{message}");
}

#[test]
fn triangle_accepts_the_suggested_spacing() {
    let input = ButtonInput {
        shape: "triangle".to_string(),
        width: 18.0,
        length: 18.0,
        corners: 6,
        thickness: 2.0,
        hole_count: 4,
        hole_diameter: 2.5,
        hole_spacing: 2.4,
        name: "Button".to_string(),
    };
    assert!(input.validate().is_ok());
}
