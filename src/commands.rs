//! Turning a validated button into engine commands.

#[cfg_attr(not(target_arch = "wasm32"), allow(unused_imports))]
use alloc::{string::String, vec, vec::Vec};
use serde_json::{json, Value};

use crate::shapes::{hole_centers, outline, ButtonSpec};

fn r6(x: f64) -> f64 {
    (x * 1.0e6).round() / 1.0e6
}

pub fn build_commands(spec: &ButtonSpec) -> Result<Vec<Value>, String> {
    let mut commands = Vec::new();

    commands.push(json!({
        "command": "sketch.create",
        "params": { "plane": "XY", "name": spec.name }
    }));

    if let Some(points) = outline(spec) {
        let pts: Vec<[f64; 2]> = points.into_iter().map(|p| [r6(p[0]), r6(p[1])]).collect();
        commands.push(json!({
            "command": "sketch.line",
            "params": { "points": pts, "closed": true, "connect": false }
        }));
    } else {
        commands.push(json!({
            "command": "sketch.circle.center",
            "params": { "center": [0.0, 0.0], "diameter": r6(spec.width) }
        }));
    }

    commands.push(json!({ "command": "sketch.finish", "params": {} }));
    commands.push(json!({
        "command": "solid.extrude",
        "params": { "distance": r6(spec.thickness), "name": spec.name, "body_name": spec.name }
    }));

    let holes = hole_centers(spec);
    if !holes.is_empty() {
        commands.push(json!({
            "command": "sketch.create",
            "params": { "plane": "XY", "name": alloc::format!("{} holes", spec.name) }
        }));
        for c in &holes {
            commands.push(json!({
                "command": "sketch.circle.center",
                "params": { "center": [r6(c[0]), r6(c[1])], "diameter": r6(spec.hole_diameter) }
            }));
        }
        commands.push(json!({ "command": "sketch.finish", "params": {} }));
        commands.push(json!({
            "command": "solid.extrude",
            "params": { "operation": "cut", "through_all": true, "name": "Holes", "targets": [spec.name] }
        }));
    }

    Ok(commands)
}

pub fn summary_json(spec: &ButtonSpec, command_count: usize) -> Value {
    json!({
        "ok": true,
        "plugin": crate::contract::PLUGIN_ID,
        "command": "button",
        "commands_run": command_count,
        "shape": spec.shape.as_str(),
        "width_mm": spec.width,
        "length_mm": spec.length,
        "thickness_mm": spec.thickness,
        "hole_count": spec.hole_count,
        "hole_diameter_mm": spec.hole_diameter,
        "hole_spacing_mm": spec.hole_spacing,
        "body": spec.name
    })
}
