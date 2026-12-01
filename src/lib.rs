//! `button-generator`: a SolidCraft plugin that creates a parametric button.

#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
#![cfg_attr(all(target_arch = "wasm32", not(test)), no_std)]

extern crate alloc;

mod commands;
pub mod contract;
mod shapes;

#[cfg(test)]
mod tests;

#[cfg(target_arch = "wasm32")]
mod bindings {
    wit_bindgen::generate!({
        world: "command-plugin",
        path: "wit/plugin.wit",
    });

    use crate::commands;
    use crate::contract::{ButtonInput, ENTRY_NAME};
    use alloc::{format, string::String, string::ToString};
    use craft::plugin::log::Level;
    use craft::plugin::types::{CommandFailure, FieldFailure, PluginError};

    fn host_error_text(error: PluginError) -> String {
        match error {
            PluginError::CommandFailed(failure) => {
                format!("command {} failed: {}", failure.command, failure.reason)
            }
            PluginError::PermissionDenied(permission) => format!("permission denied: {permission}"),
            PluginError::LimitExceeded(limit) => format!("the plugin's limit was hit: {limit}"),
            PluginError::InvalidManifest(failure) => {
                format!(
                    "the manifest is wrong ({}): {}",
                    failure.field, failure.reason
                )
            }
            PluginError::InvalidInput(failure) => {
                format!("the input is wrong ({}): {}", failure.field, failure.reason)
            }
            PluginError::Trap(reason) => format!("the plugin trapped: {reason}"),
            PluginError::Cancelled => "the plugin was cancelled".to_string(),
        }
    }

    struct ButtonGenerator;

    impl exports::craft::plugin::entry::Guest for ButtonGenerator {
        fn execute(entry: String, params: String) -> Result<String, PluginError> {
            if entry != ENTRY_NAME {
                return Err(PluginError::InvalidInput(FieldFailure {
                    field: "entry".to_string(),
                    reason: format!(
                        "unknown entry `{entry}`: this component exports `{ENTRY_NAME}`"
                    ),
                }));
            }
            let input: ButtonInput = serde_json::from_str(&params).map_err(|error| {
                PluginError::InvalidInput(FieldFailure {
                    field: "params".to_string(),
                    reason: format!("the parameters are not valid: {error}"),
                })
            })?;
            let spec = input.validate().map_err(|message| {
                PluginError::InvalidInput(FieldFailure {
                    field: "params".to_string(),
                    reason: message,
                })
            })?;

            craft::plugin::log::log(
                Level::Info,
                &format!(
                    "{}: building a {} button {}x{} mm",
                    crate::contract::PLUGIN_ID,
                    spec.shape.as_str(),
                    spec.width,
                    spec.length
                ),
            );

            let command_list = commands::build_commands(&spec).map_err(|reason| {
                PluginError::InvalidInput(FieldFailure {
                    field: "params".to_string(),
                    reason,
                })
            })?;
            let count = command_list.len();
            for (index, command) in command_list.iter().enumerate() {
                if index % 16 == 0 && craft::plugin::control::cancelled() {
                    return Err(PluginError::Cancelled);
                }
                let id = command["command"].as_str().unwrap_or_default().to_string();
                let args = command["params"].to_string();
                if let Err(error) = craft::plugin::commands::run(&id, &args) {
                    return Err(PluginError::CommandFailed(CommandFailure {
                        command: id,
                        reason: format!("step {index}: {}", host_error_text(error)),
                    }));
                }
                if index % 16 == 0 || index + 1 == count {
                    craft::plugin::control::progress(
                        index as f32 / count.max(1) as f32,
                        &format!("building the button, step {index} of {count}"),
                    );
                }
            }
            craft::plugin::control::progress(1.0, "the button is built");
            craft::plugin::log::log(
                Level::Info,
                &format!("{}: {count} commands ran", crate::contract::PLUGIN_ID),
            );

            Ok(commands::summary_json(&spec, count).to_string())
        }
    }

    export!(ButtonGenerator);
}
