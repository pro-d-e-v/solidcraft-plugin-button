//! The plugin's input schema lives in the static `plugin.json`; this module
//! keeps validation in plain Rust, tested on the host target.

#[cfg_attr(not(target_arch = "wasm32"), allow(unused_imports))]
use alloc::{format, string::String, string::ToString};
use serde::Deserialize;
use serde_json::Value;

use crate::shapes::{ButtonShape, ButtonSpec};

pub const PLUGIN_ID: &str = "button-generator";
pub const ENTRY_NAME: &str = "button";

pub fn input_schema_json() -> Value {
    serde_json::from_str(r###"{"type":"object","required":["shape","width","length","corners","thickness","hole_count","hole_diameter","hole_spacing","name"],"properties":{"shape":{"type":"string","default":"circle","enum":["circle","oval","rectangle","square","triangle","hexagon","polygon"],"title":"?????","description":"????? ????????."},"width":{"type":"number","minimum":4,"maximum":200,"default":18,"unit":"??","title":"??????","description":"??????? ??? ?????? ???????? ?? X."},"length":{"type":"number","minimum":4,"maximum":200,"default":18,"unit":"??","title":"?????","description":"????? ???????? ?? Y. ??? ?????, ????????, ????????????, ?????????????? ? ?????????????? ????????????.","x-solidcraft-visible-when":{"field":"shape","in":["oval","rectangle"]}},"corners":{"type":"integer","minimum":3,"maximum":32,"default":6,"title":"????","description":"?????????? ????? ??? ????? ???????????????.","x-solidcraft-visible-when":{"field":"shape","eq":"polygon"}},"thickness":{"type":"number","minimum":0.5,"maximum":30,"default":2,"unit":"??","title":"???????","description":"??????? ????????."},"hole_count":{"type":"integer","minimum":0,"maximum":12,"default":4,"title":"?????????","description":"?????????? ?????????: 0 ? ??? ?????????, 1 ? ?? ??????, 2+ ? ?????????? ?? ??????????."},"hole_diameter":{"type":"number","minimum":0.5,"maximum":20,"default":2.5,"unit":"??","title":"??????? ?????????","description":"??????? ??????? ?????????.","x-solidcraft-visible-when":{"field":"hole_count","in":[1,2,3,4,5,6,7,8,9,10,11,12]}},"hole_spacing":{"type":"number","minimum":1,"maximum":100,"default":5,"unit":"??","title":"?????????? ?? ??????","description":"?????????? ?? ?????? ???????? ?? ?????? ?????????. ??? 2 ????????? ? ???????? ?????????? ????? ????.","x-solidcraft-visible-when":{"field":"hole_count","in":[1,2,3,4,5,6,7,8,9,10,11,12]}},"name":{"type":"string","default":"Button","minLength":1,"maxLength":64,"title":"???","description":"??? ??????, ???????????? ? ????."}}}"###).expect("schema")
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ButtonInput {
    #[serde(default = "default_shape")]
    pub shape: String,
    #[serde(default = "default_width")]
    pub width: f64,
    #[serde(default = "default_length")]
    pub length: f64,
    #[serde(default = "default_corners")]
    pub corners: u32,
    #[serde(default = "default_thickness")]
    pub thickness: f64,
    #[serde(default = "default_hole_count")]
    pub hole_count: u32,
    #[serde(default = "default_hole_diameter")]
    pub hole_diameter: f64,
    #[serde(default = "default_hole_spacing")]
    pub hole_spacing: f64,
    #[serde(default = "default_name")]
    pub name: String,
}

fn default_shape() -> String {
    "circle".to_string()
}
fn default_width() -> f64 {
    18.0
}
fn default_length() -> f64 {
    18.0
}
fn default_corners() -> u32 {
    6
}
fn default_thickness() -> f64 {
    2.0
}
fn default_hole_count() -> u32 {
    4
}
fn default_hole_diameter() -> f64 {
    2.5
}
fn default_hole_spacing() -> f64 {
    5.0
}
fn default_name() -> String {
    "Button".to_string()
}

impl ButtonInput {
    pub fn validate(&self) -> Result<ButtonSpec, String> {
        let shape = ButtonShape::parse(&self.shape)?;
        let name = self.name.trim().to_string();
        if name.is_empty() || name.chars().count() > 64 {
            return Err("??? ?????? ???? ?? 1 ?? 64 ????????".to_string());
        }
        if !self.width.is_finite() || self.width < 4.0 || self.width > 200.0 {
            return Err("width ?????? ???? ?? 4 ?? 200 ??".to_string());
        }
        if !self.length.is_finite() || self.length < 4.0 || self.length > 200.0 {
            return Err("length ?????? ???? ?? 4 ?? 200 ??".to_string());
        }
        if !self.thickness.is_finite() || self.thickness < 0.5 || self.thickness > 30.0 {
            return Err("thickness ?????? ???? ?? 0.5 ?? 30 ??".to_string());
        }
        if self.hole_count > 12 {
            return Err("hole_count ?????? ???? ?? 0 ?? 12".to_string());
        }
        let (w, l) = match shape {
            ButtonShape::Circle
            | ButtonShape::Square
            | ButtonShape::Triangle
            | ButtonShape::Hexagon
            | ButtonShape::Polygon => (self.width, self.width),
            ButtonShape::Oval | ButtonShape::Rectangle => (self.width, self.length),
        };
        if w <= 0.0 || l <= 0.0 {
            return Err("??????? ?????? ???? ??????????????".to_string());
        }
        if let ButtonShape::Polygon = shape {
            if self.corners < 3 || self.corners > 32 {
                return Err("corners ??? polygon ?????? ???? ?? 3 ?? 32".to_string());
            }
        }
        let spec = ButtonSpec {
            shape,
            width: w,
            length: l,
            corners: self.corners,
            thickness: self.thickness,
            hole_count: self.hole_count,
            hole_diameter: self.hole_diameter,
            hole_spacing: self.hole_spacing,
            name,
        };
        if spec.hole_count > 0 {
            if !spec.hole_diameter.is_finite()
                || spec.hole_diameter < 0.5
                || spec.hole_diameter > 20.0
            {
                return Err("hole_diameter ?????? ???? ?? 0.5 ?? 20 ??".to_string());
            }
            if !spec.hole_spacing.is_finite()
                || spec.hole_spacing < 1.0
                || spec.hole_spacing > 100.0
            {
                return Err("hole_spacing ?????? ???? ?? 1 ?? 100 ??".to_string());
            }
            let margin = 0.8_f64;
            for c in crate::shapes::hole_centers(&spec) {
                let hr = spec.hole_diameter / 2.0;
                let ok = match spec.shape {
                    ButtonShape::Circle => {
                        (c[0] * c[0] + c[1] * c[1]).sqrt() + hr <= spec.width / 2.0 - margin
                    }
                    ButtonShape::Oval => {
                        let rx = spec.width / 2.0 - margin - hr;
                        let ry = spec.length / 2.0 - margin - hr;
                        rx > 0.0
                            && ry > 0.0
                            && (c[0] * c[0]) / (rx * rx) + (c[1] * c[1]) / (ry * ry) <= 1.0
                    }
                    ButtonShape::Rectangle | ButtonShape::Square => {
                        c[0].abs() + hr <= spec.width / 2.0 - margin
                            && c[1].abs() + hr <= spec.length / 2.0 - margin
                    }
                    ButtonShape::Triangle | ButtonShape::Hexagon | ButtonShape::Polygon => {
                        // Conservative: use inscribed circle of regular polygon on min radius.
                        let r = spec.width.min(spec.length) / 2.0;
                        let n = match spec.shape {
                            ButtonShape::Triangle => 3.0,
                            ButtonShape::Hexagon => 6.0,
                            _ => spec.corners as f64,
                        };
                        let inscribed = r * (core::f64::consts::PI / n).cos();
                        (c[0] * c[0] + c[1] * c[1]).sqrt() + hr <= inscribed - margin
                    }
                };
                if !ok {
                    return Err(
                        "????????? ??????? ?? ???? ???????? ??? ??????? ?????? ? ????".to_string(),
                    );
                }
            }
        }
        Ok(spec)
    }
}
