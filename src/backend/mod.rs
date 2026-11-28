//! Browser and backend integration plugin.
//!
//! Phase 1 exposes a minimal WebAssembly readiness hook that notifies the host
//! page when Bevy has initialized. Phase 7 will connect this module to the
//! Firebase TypeScript integration layer (`web/firebase.ts`).

use bevy::prelude::*;

/// Coordinates browser bridge events and future Firebase backend calls.
pub struct BackendPlugin;

impl Plugin for BackendPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, notify_browser_ready);
    }
}

/// Signals to the host DOM that the Bevy WebAssembly runtime has started.
fn notify_browser_ready() {
    #[cfg(target_arch = "wasm32")]
    {
        if let Some(window) = web_sys::window() {
            if let Ok(event) = web_sys::Event::new("bevy-ready") {
                let _ = window.dispatch_event(&event);
            }
        }
    }
}
