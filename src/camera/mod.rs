//! Camera management plugin.
//!
//! In Phase 1, spawns the 3D perspective camera with WebGL2-safe MSAA settings,
//! atmospheric distance fog, and a smooth showcase orbit around the starter city.
//! Phase 2 will extend this module into a collision-avoiding third-person player camera.

use bevy::{
    pbr::{DistanceFog, FogFalloff},
    prelude::*,
};

/// Marks and configures the Phase 1 city overview camera.
#[derive(Component)]
pub struct OverviewCamera {
    pub target: Vec3,
    pub radius: f32,
    pub height: f32,
    pub angular_speed: f32,
    pub angle: f32,
}

/// Registers the camera system.
pub struct CameraPlugin;

impl Plugin for CameraPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_overview_camera)
            .add_systems(Update, orbit_overview_camera);
    }
}

/// Spawns the primary 3D camera overlooking the starter intersection.
fn spawn_overview_camera(mut commands: Commands) {
    let overview = OverviewCamera {
        target: Vec3::new(0.0, 4.0, 0.0),
        radius: 44.0,
        height: 21.0,
        angular_speed: 0.14,
        angle: 0.72,
    };

    let initial_pos = Vec3::new(
        overview.angle.cos() * overview.radius,
        overview.height,
        overview.angle.sin() * overview.radius,
    );

    commands.spawn((
        Camera3d::default(),
        // Disable MSAA by default for consistent WebGL2 compatibility across mobile GPUs.
        Msaa::Off,
        DistanceFog {
            color: Color::srgba(0.56, 0.75, 0.92, 1.0),
            falloff: FogFalloff::Linear {
                start: 70.0,
                end: 210.0,
            },
            ..default()
        },
        Transform::from_translation(initial_pos).looking_at(overview.target, Vec3::Y),
        overview,
    ));
}

/// Smoothly orbits the camera around the starter city block.
fn orbit_overview_camera(time: Res<Time>, mut query: Query<(&mut Transform, &mut OverviewCamera)>) {
    let dt = time.delta_secs();
    for (mut transform, mut cam) in &mut query {
        cam.angle += cam.angular_speed * dt;
        let pos = Vec3::new(
            cam.angle.cos() * cam.radius,
            cam.height,
            cam.angle.sin() * cam.radius,
        );
        *transform = Transform::from_translation(pos).looking_at(cam.target, Vec3::Y);
    }
}
