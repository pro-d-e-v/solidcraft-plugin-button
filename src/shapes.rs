//! Button geometry: outline and hole placement.

use alloc::{string::String, vec, vec::Vec};
use core::f64::consts::PI;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ButtonShape {
    Circle,
    Oval,
    Rectangle,
    Square,
    Triangle,
    Hexagon,
    Polygon,
}

impl ButtonShape {
    pub fn parse(s: &str) -> Result<Self, String> {
        match s {
            "circle" => Ok(Self::Circle),
            "oval" => Ok(Self::Oval),
            "rectangle" => Ok(Self::Rectangle),
            "square" => Ok(Self::Square),
            "triangle" => Ok(Self::Triangle),
            "hexagon" => Ok(Self::Hexagon),
            "polygon" => Ok(Self::Polygon),
            _ => Err(alloc::format!("неизвестная форма: {s}")),
        }
    }
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Circle => "circle",
            Self::Oval => "oval",
            Self::Rectangle => "rectangle",
            Self::Square => "square",
            Self::Triangle => "triangle",
            Self::Hexagon => "hexagon",
            Self::Polygon => "polygon",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ButtonSpec {
    pub shape: ButtonShape,
    pub width: f64,
    pub length: f64,
    pub corners: u32,
    pub thickness: f64,
    pub hole_count: u32,
    pub hole_diameter: f64,
    pub hole_spacing: f64,
    pub name: String,
}

impl ButtonSpec {
    pub fn shape_radius_x(&self) -> f64 {
        self.width / 2.0
    }
    pub fn shape_radius_y(&self) -> f64 {
        self.length / 2.0
    }
}

fn polar(rx: f64, ry: f64, angle: f64) -> [f64; 2] {
    [rx * angle.cos(), ry * angle.sin()]
}

/// Closed counter-clockwise outline. Circle returns None (handled by sketch.circle.center).
pub fn outline(spec: &ButtonSpec) -> Option<Vec<[f64; 2]>> {
    let rx = spec.width / 2.0;
    let ry = spec.length / 2.0;
    match spec.shape {
        ButtonShape::Circle => None,
        ButtonShape::Oval => {
            let n = 96usize;
            let mut pts = Vec::with_capacity(n);
            for i in 0..n {
                let a = 2.0 * PI * (i as f64) / (n as f64);
                pts.push(polar(rx, ry, a));
            }
            Some(pts)
        }
        ButtonShape::Rectangle | ButtonShape::Square => {
            Some(vec![[ -rx, -ry], [rx, -ry], [rx, ry], [-rx, ry]])
        }
        ButtonShape::Triangle => {
            let n = 3usize;
            let mut pts = Vec::with_capacity(n);
            for i in 0..n {
                let a = PI / 2.0 + 2.0 * PI * (i as f64) / (n as f64);
                pts.push(polar(rx, ry, a));
            }
            Some(pts)
        }
        ButtonShape::Hexagon => {
            let n = 6usize;
            let mut pts = Vec::with_capacity(n);
            for i in 0..n {
                let a = 2.0 * PI * (i as f64) / (n as f64);
                pts.push(polar(rx, ry, a));
            }
            Some(pts)
        }
        ButtonShape::Polygon => {
            let n = spec.corners.max(3) as usize;
            let mut pts = Vec::with_capacity(n);
            for i in 0..n {
                let a = PI / 2.0 + 2.0 * PI * (i as f64) / (n as f64);
                pts.push(polar(rx, ry, a));
            }
            Some(pts)
        }
    }
}

/// Hole centers for the button.
pub fn hole_centers(spec: &ButtonSpec) -> Vec<[f64; 2]> {
    let n = spec.hole_count;
    if n == 0 {
        return Vec::new();
    }
    if n == 1 {
        return vec![[0.0, 0.0]];
    }
    if n == 2 {
        return vec![[ -spec.hole_spacing, 0.0], [spec.hole_spacing, 0.0]];
    }
    let mut pts = Vec::with_capacity(n as usize);
    for i in 0..n {
        let a = 2.0 * PI * (i as f64) / (n as f64) + PI / 2.0; // start at top
        pts.push([spec.hole_spacing * a.cos(), spec.hole_spacing * a.sin()]);
    }
    pts
}
