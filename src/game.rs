//! Core game plugin and high-level application state orchestration.

use bevy::prelude::*;

use crate::{
    animations::AnimationsPlugin,
    backend::BackendPlugin,
    camera::CameraPlugin,
    input::InputPlugin,
    missions::MissionsPlugin,
    networking::NetworkingPlugin,
    npcs::NpcsPlugin,
    physics::PhysicsPlugin,
    player::PlayerPlugin,
    settings::SettingsPlugin,
    ui::UiPlugin,
    vehicles::VehiclesPlugin,
    world::WorldPlugin,
};

/// Top-level lifecycle state of the game.
#[derive(States, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum GameState {
    #[default]
    Playing,
}

/// Coordinates all domain plugins for the game.
pub struct GamePlugin;

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        app.init_state::<GameState>().add_plugins((
            SettingsPlugin,
            InputPlugin,
            PhysicsPlugin,
            WorldPlugin,
            CameraPlugin,
            PlayerPlugin,
            AnimationsPlugin,
            VehiclesPlugin,
            NpcsPlugin,
            MissionsPlugin,
            UiPlugin,
            BackendPlugin,
            NetworkingPlugin,
        ));
    }
}
