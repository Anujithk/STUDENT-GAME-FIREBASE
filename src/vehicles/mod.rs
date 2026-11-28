//! Vehicle simulation and interaction domain plugin (implemented in Phase 6).

use bevy::prelude::*;

/// Registers vehicle physics, entry/exit, and driving systems.
pub struct VehiclesPlugin;

impl Plugin for VehiclesPlugin {
    fn build(&self, _app: &mut App) {}
}
