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
    serde_json::from_str(r###"{"type":"object","required":["shape","width","length","corners","thickness","hole_count","hole_diameter","hole_spacing","name"],"properties":{"shape":{"type":"string","default":"circle","enum":["circle","oval","rectangle","square","triangle","hexagon","polygon"],"title":"Форма","description":"Форма пуговицы."},"width":{"type":"number","minimum":4,"maximum":200,"default":18,"unit":"мм","title":"Ширина","description":"Диаметр или ширина пуговицы по X."},"length":{"type":"number","minimum":4,"maximum":200,"default":18,"unit":"мм","title":"Длина","description":"Длина пуговицы по Y. Для круга, квадрата, треугольника, шестиугольника и многоугольника игнорируется.","x-solidcraft-visible-when":{"field":"shape","in":["oval","rectangle"]}},"corners":{"type":"integer","minimum":3,"maximum":32,"default":6,"title":"Углы","description":"Количество углов для формы «многоугольник».","x-solidcraft-visible-when":{"field":"shape","eq":"polygon"}},"thickness":{"type":"number","minimum":0.5,"maximum":30,"default":2,"unit":"мм","title":"Толщина","description":"Толщина пуговицы."},"hole_count":{"type":"integer","minimum":0,"maximum":12,"default":4,"title":"Отверстия","description":"Количество отверстий: 0 — без отверстий, 1 — по центру, 2+ — равномерно по окружности."},"hole_diameter":{"type":"number","minimum":0.5,"maximum":20,"default":2.5,"unit":"мм","title":"Диаметр отверстия","description":"Диаметр каждого отверстия.","x-solidcraft-visible-when":{"field":"hole_count","in":[1,2,3,4,5,6,7,8,9,10,11,12]}},"hole_spacing":{"type":"number","minimum":1,"maximum":100,"default":5,"unit":"мм","title":"Расстояние от центра","description":"Расстояние от центра пуговицы до центра отверстия. Для 2 отверстий — половина расстояния между ними.","x-solidcraft-visible-when":{"field":"hole_count","in":[1,2,3,4,5,6,7,8,9,10,11,12]}},"name":{"type":"string","default":"Button","minLength":1,"maxLength":64,"title":"Имя","description":"Имя эскиза, выдавливания и тела."}}}"###).expect("schema")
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
            return Err("имя должно быть от 1 до 64 символов".to_string());
        }
        if !self.width.is_finite() || self.width < 4.0 || self.width > 200.0 {
            return Err("width должен быть от 4 до 200 мм".to_string());
        }
        if !self.length.is_finite() || self.length < 4.0 || self.length > 200.0 {
            return Err("length должен быть от 4 до 200 мм".to_string());
        }
        if !self.thickness.is_finite() || self.thickness < 0.5 || self.thickness > 30.0 {
            return Err("thickness должен быть от 0.5 до 30 мм".to_string());
        }
        if self.hole_count > 12 {
            return Err("hole_count должен быть от 0 до 12".to_string());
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
            return Err("размеры должны быть положительными".to_string());
        }
        if let ButtonShape::Polygon = shape {
            if self.corners < 3 || self.corners > 32 {
                return Err("corners для polygon должен быть от 3 до 32".to_string());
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
                return Err("hole_diameter должен быть от 0.5 до 20 мм".to_string());
            }
            if !spec.hole_spacing.is_finite()
                || spec.hole_spacing < 1.0
                || spec.hole_spacing > 100.0
            {
                return Err("hole_spacing должен быть от 1 до 100 мм".to_string());
            }
            if !holes_fit(&spec, spec.hole_spacing) {
                let mut lo = 1.0_f64;
                let mut hi = spec.hole_spacing;
                if holes_fit(&spec, lo) {
                    for _ in 0..40 {
                        let mid = (lo + hi) / 2.0;
                        if holes_fit(&spec, mid) {
                            lo = mid;
                        } else {
                            hi = mid;
                        }
                    }
                    let max = ((lo - 0.05) * 10.0).round() / 10.0;
                    return Err(format!(
                        "отверстия выходят за край пуговицы: уменьшите «Расстояние от центра» до {max:.1} мм или число отверстий"
                    ));
                }
                return Err(
                    "отверстия не помещаются даже при минимальном расстоянии от центра: уменьшите диаметр или число отверстий".to_string(),
                );
            }
        }
        Ok(spec)
    }
}

/// The same edge-distance check the validator applies, for a candidate spacing.
fn holes_fit(spec: &ButtonSpec, spacing: f64) -> bool {
    let mut probe = spec.clone();
    probe.hole_spacing = spacing;
    let margin = 0.8_f64;
    let hr = probe.hole_diameter / 2.0;
    crate::shapes::hole_centers(&probe)
        .into_iter()
        .all(|c| match probe.shape {
            ButtonShape::Circle => {
                (c[0] * c[0] + c[1] * c[1]).sqrt() + hr <= probe.width / 2.0 - margin
            }
            ButtonShape::Oval => {
                let rx = probe.width / 2.0 - margin - hr;
                let ry = probe.length / 2.0 - margin - hr;
                rx > 0.0
                    && ry > 0.0
                    && (c[0] * c[0]) / (rx * rx) + (c[1] * c[1]) / (ry * ry) <= 1.0
            }
            ButtonShape::Rectangle | ButtonShape::Square => {
                c[0].abs() + hr <= probe.width / 2.0 - margin
                    && c[1].abs() + hr <= probe.length / 2.0 - margin
            }
            ButtonShape::Triangle | ButtonShape::Hexagon | ButtonShape::Polygon => {
                // Conservative: use inscribed circle of regular polygon on min radius.
                let r = probe.width.min(probe.length) / 2.0;
                let n = match probe.shape {
                    ButtonShape::Triangle => 3.0,
                    ButtonShape::Hexagon => 6.0,
                    _ => probe.corners as f64,
                };
                let inscribed = r * (core::f64::consts::PI / n).cos();
                (c[0] * c[0] + c[1] * c[1]).sqrt() + hr <= inscribed - margin
            }
        })
}
