//! 3D open-world environment setup and environmental lighting.
//!
//! Phase 1 establishes a clean, well-lit city intersection blockout using Bevy PBR
//! materials, dynamic directional shadows, streetlights, sidewalks, parks, and buildings.
//! Temporary blockout geometry will be replaced with optimized GLB models in Phase 5.

use std::f32::consts::FRAC_PI_2;

use bevy::{
    light::{CascadeShadowConfigBuilder, light_consts::lux},
    prelude::*,
};

/// Marks the central plaza beacon so it can animate smoothly in Phase 1.
#[derive(Component)]
pub struct PlazaBeacon {
    base_y: f32,
}

/// Builds and animates the Phase 1 3D starter world.
pub struct WorldPlugin;

impl Plugin for WorldPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(ClearColor(Color::srgb(0.53, 0.74, 0.94)))
            .insert_resource(GlobalAmbientLight {
                color: Color::srgb(0.86, 0.91, 1.0),
                brightness: 320.0,
                ..default()
            })
            .add_systems(Startup, (setup_lighting, setup_starter_city))
            .add_systems(Update, animate_plaza_beacon);
    }
}

/// Spawns directional sunlight with cascaded shadows.
fn setup_lighting(mut commands: Commands) {
    commands.spawn((
        DirectionalLight {
            color: Color::srgb(1.0, 0.96, 0.88),
            illuminance: lux::RAW_SUNLIGHT * 0.35,
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::from_xyz(35.0, 55.0, 28.0).looking_at(Vec3::ZERO, Vec3::Y),
        CascadeShadowConfigBuilder {
            num_cascades: 3,
            first_cascade_far_bound: 18.0,
            maximum_distance: 140.0,
            ..default()
        }
        .build(),
    ));
}

/// Spawns the Phase 1 city intersection, sidewalks, park, streetlights, and skyline blockout.
fn setup_starter_city(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    // Shared PBR materials
    let terrain_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.22, 0.34, 0.20),
        perceptual_roughness: 0.95,
        ..default()
    });
    let asphalt_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.14, 0.15, 0.17),
        perceptual_roughness: 0.85,
        ..default()
    });
    let lane_mark_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.92, 0.82, 0.32),
        perceptual_roughness: 0.65,
        ..default()
    });
    let crosswalk_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.90, 0.91, 0.92),
        perceptual_roughness: 0.70,
        ..default()
    });
    let sidewalk_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.56, 0.57, 0.59),
        perceptual_roughness: 0.88,
        ..default()
    });
    let park_grass_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.24, 0.48, 0.22),
        perceptual_roughness: 0.92,
        ..default()
    });
    let trunk_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.36, 0.24, 0.16),
        perceptual_roughness: 0.92,
        ..default()
    });
    let foliage_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.18, 0.44, 0.19),
        perceptual_roughness: 0.85,
        ..default()
    });
    let pole_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.22, 0.24, 0.27),
        metallic: 0.75,
        perceptual_roughness: 0.38,
        ..default()
    });
    let lamp_glow_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(1.0, 0.92, 0.75),
        emissive: LinearRgba::new(3.5, 2.8, 1.8, 1.0),
        ..default()
    });

    // Base ground terrain
    commands.spawn((
        Mesh3d(meshes.add(Plane3d::default().mesh().size(240.0, 240.0))),
        MeshMaterial3d(terrain_mat),
        Transform::from_xyz(0.0, 0.0, 0.0),
    ));

    // Main East-West and North-South roads
    let road_mesh_ew = meshes.add(Cuboid::new(180.0, 0.08, 14.0));
    let road_mesh_ns = meshes.add(Cuboid::new(14.0, 0.08, 180.0));
    commands.spawn((
        Mesh3d(road_mesh_ew),
        MeshMaterial3d(asphalt_mat.clone()),
        Transform::from_xyz(0.0, 0.04, 0.0),
    ));
    commands.spawn((
        Mesh3d(road_mesh_ns),
        MeshMaterial3d(asphalt_mat),
        Transform::from_xyz(0.0, 0.045, 0.0),
    ));

    // Dashed yellow center lines outside the central intersection
    let dash_mesh_x = meshes.add(Cuboid::new(3.2, 0.02, 0.22));
    let dash_mesh_z = meshes.add(Cuboid::new(0.22, 0.02, 3.2));
    for i in 2..=12 {
        let offset = i as f32 * 6.5;
        for sign in [-1.0_f32, 1.0_f32] {
            commands.spawn((
                Mesh3d(dash_mesh_x.clone()),
                MeshMaterial3d(lane_mark_mat.clone()),
                Transform::from_xyz(sign * offset, 0.09, 0.0),
            ));
            commands.spawn((
                Mesh3d(dash_mesh_z.clone()),
                MeshMaterial3d(lane_mark_mat.clone()),
                Transform::from_xyz(0.0, 0.09, sign * offset),
            ));
        }
    }

    // Pedestrian crosswalk stripes around the central intersection
    let stripe_ns = meshes.add(Cuboid::new(0.65, 0.02, 2.6));
    let stripe_ew = meshes.add(Cuboid::new(2.6, 0.02, 0.65));
    for lane in -3..=3 {
        let offset = lane as f32 * 1.65;
        for sign in [-1.0_f32, 1.0_f32] {
            commands.spawn((
                Mesh3d(stripe_ns.clone()),
                MeshMaterial3d(crosswalk_mat.clone()),
                Transform::from_xyz(offset, 0.095, sign * 9.2),
            ));
            commands.spawn((
                Mesh3d(stripe_ew.clone()),
                MeshMaterial3d(crosswalk_mat.clone()),
                Transform::from_xyz(sign * 9.2, 0.095, offset),
            ));
        }
    }

    // Four raised city-block sidewalk pads around the intersection
    let block_pad_mesh = meshes.add(Cuboid::new(56.0, 0.22, 56.0));
    let quadrants = [
        (-37.0_f32, -37.0_f32),
        (37.0_f32, -37.0_f32),
        (-37.0_f32, 37.0_f32),
        (37.0_f32, 37.0_f32),
    ];
    for (qx, qz) in quadrants {
        commands.spawn((
            Mesh3d(block_pad_mesh.clone()),
            MeshMaterial3d(sidewalk_mat.clone()),
            Transform::from_xyz(qx, 0.11, qz),
        ));
    }

    // City Park in the South-West quadrant (-37, 37)
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(46.0, 0.08, 46.0))),
        MeshMaterial3d(park_grass_mat),
        Transform::from_xyz(-34.0, 0.25, 34.0),
    ));

    // Trees inside the park and along avenues
    let trunk_mesh = meshes.add(Cylinder::new(0.32, 3.0));
    let canopy_mesh = meshes.add(Sphere::new(2.1).mesh().ico(2).unwrap());
    let tree_positions = [
        Vec3::new(-18.0, 0.25, 18.0),
        Vec3::new(-28.0, 0.25, 20.0),
        Vec3::new(-20.0, 0.25, 30.0),
        Vec3::new(-38.0, 0.25, 25.0),
        Vec3::new(-44.0, 0.25, 42.0),
        Vec3::new(-25.0, 0.25, 44.0),
        Vec3::new(15.0, 0.22, 15.0),
        Vec3::new(15.0, 0.22, -15.0),
        Vec3::new(-15.0, 0.22, -15.0),
    ];
    for pos in tree_positions {
        commands.spawn((
            Mesh3d(trunk_mesh.clone()),
            MeshMaterial3d(trunk_mat.clone()),
            Transform::from_xyz(pos.x, pos.y + 1.5, pos.z),
            children![(
                Mesh3d(canopy_mesh.clone()),
                MeshMaterial3d(foliage_mat.clone()),
                Transform::from_xyz(0.0, 2.2, 0.0),
            )],
        ));
    }

    // Streetlights at the 4 corners and along the avenue
    let pole_mesh = meshes.add(Cylinder::new(0.11, 5.4));
    let arm_mesh = meshes.add(Cuboid::new(1.4, 0.1, 0.1));
    let bulb_mesh = meshes.add(Cuboid::new(0.42, 0.12, 0.24));
    let light_spots = [
        (Vec3::new(8.5, 0.22, 8.5), -FRAC_PI_2 * 0.5),
        (Vec3::new(-8.5, 0.22, 8.5), FRAC_PI_2 * 0.5),
        (Vec3::new(8.5, 0.22, -8.5), -FRAC_PI_2 * 1.5),
        (Vec3::new(-8.5, 0.22, -8.5), FRAC_PI_2 * 1.5),
        (Vec3::new(8.5, 0.22, 26.0), 0.0),
        (Vec3::new(-8.5, 0.22, -26.0), std::f32::consts::PI),
    ];
    for (pos, yaw) in light_spots {
        commands.spawn((
            Mesh3d(pole_mesh.clone()),
            MeshMaterial3d(pole_mat.clone()),
            Transform::from_xyz(pos.x, pos.y + 2.7, pos.z).with_rotation(Quat::from_rotation_y(yaw)),
            children![
                (
                    Mesh3d(arm_mesh.clone()),
                    MeshMaterial3d(pole_mat.clone()),
                    Transform::from_xyz(-0.6, 2.65, 0.0),
                ),
                (
                    Mesh3d(bulb_mesh.clone()),
                    MeshMaterial3d(lamp_glow_mat.clone()),
                    Transform::from_xyz(-1.2, 2.55, 0.0),
                ),
            ],
        ));
    }

    // Modern city block buildings (commercial towers + residential mid-rises)
    struct BuildingSpec {
        pos: Vec2,
        size: Vec3,
        color: Color,
        roughness: f32,
        metallic: f32,
    }

    let buildings = [
        // North-East commercial tower cluster
        BuildingSpec {
            pos: Vec2::new(24.0, -24.0),
            size: Vec3::new(14.0, 32.0, 14.0),
            color: Color::srgb(0.28, 0.39, 0.49),
            roughness: 0.24,
            metallic: 0.65,
        },
        BuildingSpec {
            pos: Vec2::new(44.0, -22.0),
            size: Vec3::new(16.0, 22.0, 14.0),
            color: Color::srgb(0.66, 0.64, 0.60),
            roughness: 0.72,
            metallic: 0.10,
        },
        BuildingSpec {
            pos: Vec2::new(26.0, -45.0),
            size: Vec3::new(16.0, 42.0, 16.0),
            color: Color::srgb(0.20, 0.30, 0.42),
            roughness: 0.18,
            metallic: 0.75,
        },
        // North-West residential & commercial mix
        BuildingSpec {
            pos: Vec2::new(-25.0, -24.0),
            size: Vec3::new(16.0, 18.0, 14.0),
            color: Color::srgb(0.76, 0.70, 0.62),
            roughness: 0.80,
            metallic: 0.05,
        },
        BuildingSpec {
            pos: Vec2::new(-46.0, -25.0),
            size: Vec3::new(15.0, 26.0, 16.0),
            color: Color::srgb(0.55, 0.58, 0.62),
            roughness: 0.55,
            metallic: 0.25,
        },
        BuildingSpec {
            pos: Vec2::new(-28.0, -46.0),
            size: Vec3::new(18.0, 14.0, 14.0),
            color: Color::srgb(0.68, 0.52, 0.44),
            roughness: 0.85,
            metallic: 0.05,
        },
        // South-East urban block
        BuildingSpec {
            pos: Vec2::new(25.0, 25.0),
            size: Vec3::new(15.0, 20.0, 16.0),
            color: Color::srgb(0.45, 0.48, 0.52),
            roughness: 0.50,
            metallic: 0.30,
        },
        BuildingSpec {
            pos: Vec2::new(46.0, 28.0),
            size: Vec3::new(16.0, 30.0, 15.0),
            color: Color::srgb(0.32, 0.42, 0.50),
            roughness: 0.26,
            metallic: 0.60,
        },
        BuildingSpec {
            pos: Vec2::new(28.0, 48.0),
            size: Vec3::new(18.0, 16.0, 14.0),
            color: Color::srgb(0.72, 0.68, 0.63),
            roughness: 0.78,
            metallic: 0.08,
        },
    ];

    let roof_cap_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.24, 0.26, 0.28),
        perceptual_roughness: 0.75,
        ..default()
    });

    for b in buildings {
        let wall_mat = materials.add(StandardMaterial {
            base_color: b.color,
            perceptual_roughness: b.roughness,
            metallic: b.metallic,
            ..default()
        });
        let center_y = 0.22 + b.size.y * 0.5;
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(b.size.x, b.size.y, b.size.z))),
            MeshMaterial3d(wall_mat),
            Transform::from_xyz(b.pos.x, center_y, b.pos.y),
            children![(
                Mesh3d(meshes.add(Cuboid::new(b.size.x * 0.55, 1.2, b.size.z * 0.55))),
                MeshMaterial3d(roof_cap_mat.clone()),
                Transform::from_xyz(0.0, b.size.y * 0.5 + 0.6, 0.0),
            )],
        ));
    }

    // Animated central park landmark beacon to confirm live 60 FPS rendering
    let beacon_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.25, 0.85, 0.95),
        emissive: LinearRgba::new(0.4, 2.2, 3.0, 1.0),
        metallic: 0.3,
        perceptual_roughness: 0.2,
        ..default()
    });
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(1.4, 1.4, 1.4))),
        MeshMaterial3d(beacon_mat),
        Transform::from_xyz(-20.0, 2.4, 22.0),
        PlazaBeacon { base_y: 2.4 },
    ));
}

/// Gently bobs and rotates the park landmark beacon.
fn animate_plaza_beacon(time: Res<Time>, mut query: Query<(&mut Transform, &PlazaBeacon)>) {
    let elapsed = time.elapsed_secs();
    for (mut transform, beacon) in &mut query {
        transform.translation.y = beacon.base_y + (elapsed * 1.8).sin() * 0.35;
        transform.rotation = Quat::from_rotation_y(elapsed * 0.9) * Quat::from_rotation_x(0.45);
    }
}
