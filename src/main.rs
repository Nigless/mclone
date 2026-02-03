use std::f32::consts;

use bevy::{
    prelude::*,
    window::{CursorGrabMode, CursorOptions},
};

use crate::{
    asset_collection::AssetCollectionPlugin,
    chunk::ChunkPlugin,
    controlled::Controlled,
    generator::GeneratorPlugin,
    main_camera::SetAsMainCamera,
    spectator::{Spectator, SpectatorPlugin},
    transform::{TransformPlugin, Translation},
};
mod asset_collection;
mod chunk;
mod controlled;
mod generator;
mod interpolated;
mod main_camera;
mod spectator;
mod transform;
mod utils;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins((
            TransformPlugin,
            SpectatorPlugin,
            AssetCollectionPlugin,
            ChunkPlugin,
            GeneratorPlugin,
        ))
        .insert_resource(ClearColor(Color::linear_rgb(0.5, 0.75, 1.0)))
        .insert_resource(AmbientLight {
            color: Color::linear_rgb(0.5, 0.75, 1.0),
            brightness: 1500.0,
            ..Default::default()
        })
        .add_systems(Startup, (startup, mouse_lock))
        .run();
}

fn startup(mut commands: Commands) {
    commands.spawn((
        DirectionalLight {
            illuminance: light_consts::lux::AMBIENT_DAYLIGHT,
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

fn mouse_lock(mut options: Single<&mut CursorOptions>) {
    options.grab_mode = CursorGrabMode::Locked;
    options.visible = false;
}
