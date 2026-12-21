# solidcraft-plugin-button

![Button in the SolidCraft editor](docs/button-preview.png)

A [SolidCraft](https://github.com/tangency-labs/solidcraft) plugin that creates a
parametric button at the origin of a design.

The plugin is a WebAssembly component against the SolidCraft plugin contract:
world `craft:plugin@0.1.0`, capability `commands@0.1`. It changes the model only
through engine commands (`sketch.create`, `sketch.line`,
`sketch.circle.center`, `sketch.finish`, `solid.extrude`), so edits are
undoable/journaled and the design opens without the plugin installed.

## Status

Built for SolidCraft 0.68.0 plugin host (phase 1, `commands@0.1`); checked with
`solidcraft-cli 0.68.0` (`plugin check`: no problems, `plugin test`: 2 passed).
Install the release zip and open **Plugins › Создать пуговицу…** or the **Model** tab. The
`length` field is shown for oval/rectangle; `corners` is shown for polygon;
hole fields are shown when `hole_count > 0`.

## Parameters

| Parameter | Range | Default | Meaning |
|---|---|---:|---|
| `shape` | enum | `circle` | `circle`, `oval`, `rectangle`, `square`, `triangle`, `hexagon`, `polygon` |
| `width` | 4–200 mm | 18 mm | Diameter/width by X |
| `length` | 4–200 mm | 18 mm | Length by Y for oval/rectangle; ignored for regular shapes |
| `corners` | 3–32 | 6 | Polygon corner count |
| `thickness` | 0.5–30 mm | 2 mm | Button thickness |
| `hole_count` | 0–12 | 4 | 0 none, 1 center, 2 horizontal pair, 3+ evenly on a circle |
| `hole_diameter` | 0.5–20 mm | 2.5 mm | Hole diameter |
| `hole_spacing` | 1–100 mm | 5 mm | Distance from button center to hole center |
| `name` | 1–64 chars | `Button` | Sketch/extrude/body name |

## Install

1. Download `button-generator-<version>.zip` from Releases (Assets, not Source code zip).
2. In SolidCraft: **Preferences › Plugins › Install plugin…**, or unpack into:

   | System | Plugins folder |
   |---|---|
   | Windows | `%LOCALAPPDATA%\SolidCraft\plugins\button-generator\` |
   | macOS | `~/Library/Application Support/SolidCraft/plugins/button-generator/` |
   | Linux | `~/.local/share/solidcraft/plugins/button-generator/` |

3. Restart SolidCraft if unpacked by hand.

In SolidCraft 0.68.0, **Preferences › Plugins › Install from URL** also installs
the latest release from `pro-d-e-v/solidcraft-plugin-button` (or its release URL).

## Build

```sh
rustup target add wasm32-unknown-unknown
cargo build --release --target wasm32-unknown-unknown
```

## Tests

```sh
cargo fmt --check
cargo test
cargo clippy --all-targets -- -D warnings
```

CI also stages the package and runs `solidcraft-cli plugin test --require-cases`.
