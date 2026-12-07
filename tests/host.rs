//! Integration tests that run the built component on the real plugin host.

use craft_plugin::{parse_manifest, CommandSchema, Effect, FileGrant, PluginHost, Result};
use serde_json::{json, Value};

const COMMANDS: &[&str] = &[
    "sketch.circle.center",
    "sketch.create",
    "sketch.finish",
    "sketch.line",
    "solid.extrude",
];

struct StubHost {
    commands: Vec<(String, Value)>,
    run_calls: usize,
    committed: bool,
    rolled_back: bool,
}

impl StubHost {
    fn new() -> Self {
        StubHost {
            commands: Vec::new(),
            run_calls: 0,
            committed: false,
            rolled_back: false,
        }
    }
}

impl PluginHost for StubHost {
    fn command_catalog(&self) -> Vec<CommandSchema> {
        COMMANDS
            .iter()
            .map(|name| CommandSchema {
                name: (*name).to_string(),
                input_schema: json!({}),
                output_schema: json!({}),
                effect: Effect::Edit,
                group: None,
            })
            .collect()
    }

    fn run_command(&mut self, name: &str, args: &Value) -> Result<Value> {
        self.run_calls += 1;
        self.commands.push((name.to_string(), args.clone()));
        Ok(json!({}))
    }

    fn begin_transaction(&mut self) -> Result<()> {
        Ok(())
    }
    fn commit_transaction(&mut self) -> Result<()> {
        self.committed = true;
        Ok(())
    }
    fn rollback_transaction(&mut self) -> Result<()> {
        self.rolled_back = true;
        Ok(())
    }
    fn granted_folders(&self) -> Vec<FileGrant> {
        Vec::new()
    }
    fn log(&mut self, _message: &str) {}
    fn progress(&mut self, _fraction: f32, _message: &str) {}
}

fn parsed_manifest() -> craft_plugin::Manifest {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("plugin.json");
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("plugin.json is missing: {e}"));
    parse_manifest(&bytes, "button-generator")
        .unwrap_or_else(|e| panic!("the host refuses our manifest: {e:?}"))
}

fn component_bytes() -> Vec<u8> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target/wasm32-unknown-unknown/release/solidcraft_plugin_button.wasm");
    let module = std::fs::read(&path).unwrap_or_else(|e| {
        panic!(
            "build the core module first: cargo build --release --target wasm32-unknown-unknown ({path:?}): {e}"
        )
    });
    wit_component::ComponentEncoder::default()
        .validate(true)
        .module(&module)
        .and_then(|mut encoder| encoder.encode())
        .unwrap_or_else(|e| panic!("the core module does not lift into a component: {e}"))
}

fn default_params() -> Value {
    json!({
        "shape": "circle", "width": 18.0, "length": 18.0, "corners": 6,
        "thickness": 2.0, "hole_count": 4, "hole_diameter": 2.5, "hole_spacing": 4.0, "name": "Button"
    })
}

#[test]
fn the_merged_host_accepts_the_static_manifest() {
    let manifest = parsed_manifest();
    assert_eq!(manifest.id, "button-generator");
    assert_eq!(manifest.version, env!("CARGO_PKG_VERSION"));
    assert_eq!(manifest.capabilities, vec!["commands@0.1".to_string()]);
    let runtime = manifest.runtime.expect("runtime");
    assert_eq!(runtime.module, "button-generator.wasm");
    assert_eq!(runtime.entries.len(), 1);
    assert_eq!(runtime.entries[0].name, "button");
    assert_eq!(runtime.entries[0].effect, Effect::Edit);
    for command in COMMANDS {
        assert!(
            runtime.commands.contains(*command),
            "{command} not declared"
        );
    }
}

#[test]
fn the_manifest_input_schema_matches_the_validator() {
    let manifest = parsed_manifest();
    let runtime = manifest.runtime.expect("runtime");
    let declared = &runtime.entries[0].input_schema;
    let checked = solidcraft_plugin_button::contract::input_schema_json();
    assert_eq!(declared, &checked);
}

#[test]
fn the_entry_carries_a_menu_and_ribbon_slot() {
    let manifest = parsed_manifest();
    let entry = &manifest.runtime.expect("runtime").entries[0];
    assert_eq!(entry.slots.len(), 2);
    let menu = serde_json::to_value(&entry.slots[0]).unwrap_or_default();
    assert_eq!(menu["kind"], "menu");
    assert_eq!(menu["name"], "Создать пуговицу…");
    let ribbon = serde_json::to_value(&entry.slots[1]).unwrap_or_default();
    assert_eq!(ribbon["kind"], "ribbon");
    assert_eq!(ribbon["name"], "Model");
}

#[test]
fn the_component_runs_through_the_real_host() {
    let manifest = parsed_manifest();
    let (host, result) = craft_plugin_wasm::run(
        StubHost::new(),
        &manifest,
        &component_bytes(),
        "button",
        &default_params(),
    );
    let summary = result.unwrap_or_else(|e| panic!("run failed: {e:?}"));
    assert_eq!(summary["ok"], true);
    assert_eq!(summary["shape"], "circle");
    assert_eq!(summary["commands_run"], 11);
    assert_eq!(summary["body"], "Button");
    assert!(host.committed);
    assert!(!host.rolled_back);
    assert_eq!(host.commands.last().unwrap().0, "solid.extrude");
}
