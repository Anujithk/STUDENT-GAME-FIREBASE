//! Future multiplayer networking architecture boundary.
//!
//! Kept strictly decoupled from Firestore persistence (`backend`) so real-time
//! authoritative state synchronization can be added cleanly after single-player
//! gameplay stabilizes.

use bevy::prelude::*;

/// Registers real-time session and replication hooks.
pub struct NetworkingPlugin;

impl Plugin for NetworkingPlugin {
    fn build(&self, _app: &mut App) {}
}
