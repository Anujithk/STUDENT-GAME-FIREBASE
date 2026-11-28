//! Cross-platform input abstraction plugin (desktop in Phase 2, mobile touch in Phase 3).

use bevy::prelude::*;

/// Registers unified keyboard, mouse, touch, and gamepad input mappings.
pub struct InputPlugin;

impl Plugin for InputPlugin {
    fn build(&self, _app: &mut App) {}
}
