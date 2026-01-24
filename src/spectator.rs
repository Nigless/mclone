use std::{collections::HashMap, f32::consts};

use bevy::{
    app::{App, First, FixedFirst, FixedPreUpdate, Plugin, PreUpdate},
    camera::Camera3d,
    ecs::{
        component::Component,
        entity::Entity,
        event::{EventReader, Trigger},
        lifecycle::Add,
        message::MessageReader,
        observer::On,
        query::Added,
        resource::Resource,
        system::{Commands, Query, Res, ResMut},
    },
    input::{ButtonInput, keyboard::KeyCode, mouse::MouseMotion},
    math::{Quat, Vec2, Vec3},
    transform::commands,
};

use crate::{
    interpolated::Interpolated,
    transform::{Rotation, Translation},
};

#[derive(Resource)]
struct SpectatorBindings {
    items: HashMap<String, KeyCode>,
}

impl SpectatorBindings {
    fn with(mut self, name: &str, key: KeyCode) -> Self {
        self.items.insert(name.to_owned(), key);
        self
    }

    fn get(&self, name: &str) -> KeyCode {
        self.items.get(name).cloned().unwrap()
    }
}

impl Default for SpectatorBindings {
    fn default() -> Self {
        Self {
            items: Default::default(),
        }
        .with("move_left", /*         */ KeyCode::KeyA)
        .with("move_right", /*        */ KeyCode::KeyD)
        .with("move_forward", /*      */ KeyCode::KeyW)
        .with("move_backward", /*     */ KeyCode::KeyS)
        .with("move_up", /*           */ KeyCode::Space)
        .with("move_down", /*         */ KeyCode::ControlLeft)
        .with("boost", /*             */ KeyCode::ShiftLeft)
    }
}

#[derive(Resource, Default, PartialEq)]
pub struct SpectatorInput {
    pub moving: Vec3,
    pub looking: Vec2,
    pub boosting: bool,
}

impl SpectatorInput {
    pub fn is_moving(input: Res<SpectatorInput>) -> bool {
        input.moving.length() > 0.0
    }
}

#[derive(Component, Default)]
pub struct Spectator {
    tilt: f32,
    rotation: f32,
}

pub struct SpectatorPlugin;

impl Plugin for SpectatorPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(SpectatorBindings::default())
            .insert_resource(SpectatorInput::default());

        app.add_systems(PreUpdate, (rotate_spectator, update_input))
            .add_systems(FixedPreUpdate, move_spectator)
            .add_observer(spawn_spectator);
    }
}

fn spawn_spectator(
    trigger: On<Add, Spectator>,
    mut commands: Commands,
    spectator_q: Query<Option<&Translation>>,
) {
    let entity = trigger.entity;

    let Ok(translation) = spectator_q.get(entity) else {
        return;
    };

    let translation = translation.cloned().unwrap_or_default();

    commands.entity(entity).insert_if_new((
        Camera3d::default(),
        Interpolated::new(translation).with_speed(1.0 / 60.0),
        Rotation::default(),
    ));
}

fn update_input(
    mut mouse: MessageReader<MouseMotion>,
    keyboard: Res<ButtonInput<KeyCode>>,
    bindings: Res<SpectatorBindings>,
    mut input: ResMut<SpectatorInput>,
) {
    input.looking = Vec2::ZERO;

    for event in mouse.read().into_iter() {
        input.looking += -event.delta * 0.005;
    }

    input.boosting = false;

    if keyboard.pressed(bindings.get("boost")) {
        input.boosting = true;
    }

    input.moving = Vec3::ZERO;

    if keyboard.pressed(bindings.get("move_right")) {
        input.moving += Vec3::X;
    }

    if keyboard.pressed(bindings.get("move_left")) {
        input.moving += Vec3::NEG_X;
    }

    if keyboard.pressed(bindings.get("move_backward")) {
        input.moving += Vec3::Z;
    }

    if keyboard.pressed(bindings.get("move_forward")) {
        input.moving += Vec3::NEG_Z;
    }

    if keyboard.pressed(bindings.get("move_up")) {
        input.moving += Vec3::Y;
    }

    if keyboard.pressed(bindings.get("move_down")) {
        input.moving += Vec3::NEG_Y;
    }
}

fn rotate_spectator(
    input: Res<SpectatorInput>,
    mut entity_q: Query<(&mut Spectator, &mut Rotation)>,
) {
    for (mut spectator, mut rotation) in entity_q.iter_mut() {
        spectator.tilt = (spectator.tilt + input.looking.y)
            .min(consts::PI / 2.0)
            .max(-consts::PI / 2.0);

        spectator.rotation = (spectator.rotation + input.looking.x).rem_euclid(consts::PI * 2.0);

        rotation.value =
            Quat::from_rotation_y(spectator.rotation) * Quat::from_rotation_x(spectator.tilt);
    }
}

fn move_spectator(
    input: Res<SpectatorInput>,
    mut entity_q: Query<(&Spectator, &mut Interpolated<Translation>)>,
) {
    let mut speed = 1.0;

    if input.boosting {
        speed = 3.0;
    }

    for (spectator, mut translation) in entity_q.iter_mut() {
        let direction =
            Quat::from_rotation_y(spectator.rotation) * input.moving.normalize_or_zero();

        translation.get().value += (direction * speed).into();
    }
}
