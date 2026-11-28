//! Heads-up display and menu UI plugin.
//!
//! Phase 1 renders a lightweight status overlay with live FPS diagnostics.
//! Phases 3, 7, and 8 will expand this with responsive mobile controls,
//! authentication screens, mission trackers, and settings menus.

use bevy::{
    diagnostic::{DiagnosticsStore, FrameTimeDiagnosticsPlugin},
    prelude::*,
};

use crate::settings::GameSettings;

/// Marks the FPS text node in the Phase 1 status overlay.
#[derive(Component)]
struct FpsReadoutText;

/// Registers diagnostics and Phase 1 HUD elements.
pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(FrameTimeDiagnosticsPlugin::default())
            .add_systems(Startup, spawn_phase_banner)
            .add_systems(Update, update_fps_readout);
    }
}

/// Spawns a compact, unobtrusive status card in the top-left corner.
fn spawn_phase_banner(mut commands: Commands, settings: Res<GameSettings>) {
    let quality_label = settings.graphics_preset.label();

    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: px(12),
                left: px(12),
                padding: UiRect::axes(px(12), px(8)),
                flex_direction: FlexDirection::Column,
                row_gap: px(2),
                border_radius: BorderRadius::all(px(8)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.05, 0.08, 0.14, 0.72)),
        ))
        .with_children(|parent| {
            parent.spawn((
                Text::new(format!("OPENWORLD 3D • PHASE 1 • {quality_label}")),
                TextFont {
                    font_size: FontSize::Px(14.0),
                    ..default()
                },
                TextColor(Color::srgb(0.45, 0.88, 1.0)),
            ));
            parent.spawn((
                Text::new("FPS: --"),
                TextFont {
                    font_size: FontSize::Px(12.0),
                    ..default()
                },
                TextColor(Color::srgb(0.90, 0.94, 0.98)),
                FpsReadoutText,
            ));
        });
}

/// Updates the FPS counter from Bevy's frame time diagnostics.
fn update_fps_readout(
    diagnostics: Res<DiagnosticsStore>,
    mut query: Query<&mut Text, With<FpsReadoutText>>,
) {
    let Some(fps) = diagnostics
        .get(&FrameTimeDiagnosticsPlugin::FPS)
        .and_then(|d| d.smoothed())
    else {
        return;
    };

    for mut text in &mut query {
        text.0 = format!("FPS: {fps:.0}");
    }
}
