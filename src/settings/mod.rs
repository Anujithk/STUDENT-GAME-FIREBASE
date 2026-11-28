//! Graphics, audio, and runtime quality preset configuration.
//!
//! Provides `Low`, `Medium`, and `High` presets designed for entry-level phones,
//! mid-range mobile/desktop devices, and high-end GPUs.

use bevy::{audio::Volume, light::DirectionalLightShadowMap, prelude::*};

/// Cross-platform graphics quality tiers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum GraphicsPreset {
    /// Entry-level phones and integrated GPUs (lower shadow map cost).
    Low,
    /// Balanced visual quality and frame rate for mobile and desktop browsers.
    #[default]
    Medium,
    /// Full shadow resolution and richer lighting for desktop / flagship devices.
    High,
}

impl GraphicsPreset {
    /// Human-readable label for HUD and settings menus.
    pub fn label(self) -> &'static str {
        match self {
            Self::Low => "Low",
            Self::Medium => "Medium",
            Self::High => "High",
        }
    }

    /// Directional shadow map resolution in pixels for this preset.
    pub fn shadow_map_size(self) -> usize {
        match self {
            Self::Low => 1024,
            Self::Medium => 2048,
            Self::High => 4096,
        }
    }

    /// Selects an appropriate initial preset for the current platform/viewport.
    pub fn detect_default() -> Self {
        #[cfg(target_arch = "wasm32")]
        {
            if let Some(window) = web_sys::window() {
                if let Ok(width) = window.inner_width() {
                    if let Some(w) = width.as_f64() {
                        if w < 768.0 {
                            return Self::Low;
                        }
                        if w >= 1440.0 {
                            return Self::High;
                        }
                    }
                }
            }
            Self::Medium
        }

        #[cfg(not(target_arch = "wasm32"))]
        {
            Self::High
        }
    }
}

/// Active graphics and audio settings resource.
#[derive(Resource, Debug, Clone)]
pub struct GameSettings {
    pub graphics_preset: GraphicsPreset,
    pub master_volume: f32,
}

impl Default for GameSettings {
    fn default() -> Self {
        Self {
            graphics_preset: GraphicsPreset::detect_default(),
            master_volume: 0.8,
        }
    }
}

/// Registers settings resources and applies Phase 1 rendering/audio defaults.
pub struct SettingsPlugin;

impl Plugin for SettingsPlugin {
    fn build(&self, app: &mut App) {
        let settings = GameSettings::default();
        let shadow_size = settings.graphics_preset.shadow_map_size();
        let volume = Volume::Linear(settings.master_volume);

        app.insert_resource(settings)
            .insert_resource(DirectionalLightShadowMap { size: shadow_size })
            .insert_resource(GlobalVolume::new(volume));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn presets_expose_expected_shadow_sizes_and_labels() {
        assert_eq!(GraphicsPreset::Low.shadow_map_size(), 1024);
        assert_eq!(GraphicsPreset::Medium.shadow_map_size(), 2048);
        assert_eq!(GraphicsPreset::High.shadow_map_size(), 4096);

        assert_eq!(GraphicsPreset::Low.label(), "Low");
        assert_eq!(GraphicsPreset::Medium.label(), "Medium");
        assert_eq!(GraphicsPreset::High.label(), "High");
    }
}
