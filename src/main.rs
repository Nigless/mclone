use std::{ops::Sub, str::FromStr};

use bevy::{camera::primitives, color::palettes, pbr::wireframe::WireframePlugin, prelude::*};
use bevy_inspector_egui::{bevy_egui::EguiPlugin, quick::WorldInspectorPlugin};
use num_bigint::BigInt;
use num_traits::Float;

use crate::{
    chunk::{BlockMap, CHUNK_HEIGHT, ChunkPlugin, mesh_builder::Face},
    controlled::Controlled,
    generator::{Generator, GeneratorPlugin},
    interpolated::Lerp,
    main_camera::SetAsMainCamera,
    spectator::{Spectator, SpectatorPlugin},
    transform::{BigFixed, BigVec3, Rotation, TransformPlugin, Translation},
};
mod chunk;
mod controlled;
mod generator;
mod interpolated;
mod main_camera;
mod spectator;
mod transform;

fn main() {
    App::new()
        .add_plugins((DefaultPlugins, WireframePlugin::default()))
        .add_plugins((EguiPlugin::default(), WorldInspectorPlugin::new()))
        .add_plugins((
            TransformPlugin,
            SpectatorPlugin,
            ChunkPlugin,
            GeneratorPlugin,
        ))
        .add_systems(Startup, startup)
        .run();
}

fn startup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::from_size(Vec3::ONE * 1.0))),
        MeshMaterial3d(materials.add(StandardMaterial::from_color(palettes::basic::RED))),
        Translation::default(),
    ));

    // * floor
    commands.spawn((
        Mesh3d(meshes.add(Plane3d::new(Vec3::Y, Vec2::ONE * 10.0))),
        MeshMaterial3d(materials.add(StandardMaterial::from_color(palettes::basic::WHITE))),
        Translation::default(),
    ));

    // * spectator
    commands
        .spawn((Controlled, Spectator::default(), Translation::default()))
        .set_as_main_camera();
}
