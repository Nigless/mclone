use std::{f32::consts, ops::Sub, str::FromStr};

use bevy::{
    camera::primitives, color::palettes, dev_tools::fps_overlay::FpsOverlayPlugin,
    pbr::wireframe::WireframePlugin, prelude::*,
};
use bevy_inspector_egui::{bevy_egui::EguiPlugin, quick::WorldInspectorPlugin};
use num_bigint::BigInt;
use num_traits::Float;

use crate::{
    asset_collection::{AssetCollection, AssetCollectionPlugin},
    chunk::{BlockMap, CHUNK_HEIGHT, ChunkPlugin, mesh_builder::Face},
    controlled::Controlled,
    generator::{Generator, GeneratorPlugin},
    main_camera::SetAsMainCamera,
    spectator::{Spectator, SpectatorPlugin},
    transform::{Rotation, TransformPlugin, Translation},
};
mod asset_collection;
mod chunk;
mod controlled;
mod generator;
mod interpolated;
mod utils;
mod main_camera;
mod spectator;
mod transform;

fn main() {
    App::new()
        .add_plugins((
            DefaultPlugins,
            WireframePlugin::default(),
            FpsOverlayPlugin::default(),
        ))
        .add_plugins((EguiPlugin::default(), WorldInspectorPlugin::new()))
        .add_plugins((
            TransformPlugin,
            AssetCollectionPlugin,
            SpectatorPlugin,
            ChunkPlugin,
            GeneratorPlugin,
        ))
        .insert_resource(AmbientLight::NONE)
        .add_systems(Startup, startup)
        .run();
}

fn startup(mut commands: Commands) {
    commands.spawn((
        DirectionalLight {
            illuminance: light_consts::lux::OVERCAST_DAY,
            shadows_enabled: true,
            ..default()
        },
        Transform::from_rotation(Quat::from_rotation_x(-consts::PI / 4.)),
    ));

    // * spectator
    commands
        .spawn((Controlled, Spectator::default(), Translation::default()))
        .set_as_main_camera();
}
