//! Application entry point for the cross-platform 3D open-world browser game.
//!
//! Configures Bevy's `DefaultPlugins` for both native desktop targets and WebAssembly
//! browser targets (WebGL2 fallback by default, or WebGPU when compiled with `bevy/webgpu`),
//! and mounts [`game::GamePlugin`].

mod animations;
mod backend;
mod camera;
mod game;
mod input;
mod missions;
mod networking;
mod npcs;
mod physics;
mod player;
mod settings;
mod ui;
mod vehicles;
mod world;

use bevy::{
    asset::AssetMetaCheck,
    prelude::*,
    window::{PresentMode, WindowResolution},
};

use crate::game::GamePlugin;

fn main() {
    #[cfg(target_arch = "wasm32")]
    console_error_panic_hook::set_once();

    App::new()
        .add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "OpenWorld 3D — Phase 1".into(),
                        resolution: WindowResolution::new(1280, 720),
                        present_mode: PresentMode::AutoVsync,
                        // Matches the `#game-canvas` element in `web/index.html` on WASM.
                        canvas: Some("#game-canvas".into()),
                        // Resize the WebGL/WebGPU surface automatically to fit the browser viewport.
                        fit_canvas_to_parent: true,
                        // Allow browser shortcuts (F5, DevTools) during development while
                        // mobile touch behavior is controlled cleanly in `web/mobile.css`.
                        prevent_default_event_handling: false,
                        ..default()
                    }),
                    ..default()
                })
                .set(AssetPlugin {
                    // Avoid unnecessary `.meta` HTTP 404 requests when serving static web assets.
                    meta_check: AssetMetaCheck::Never,
                    ..default()
                }),
        )
        .add_plugins(GamePlugin)
        .run();
}
