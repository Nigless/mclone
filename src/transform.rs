use core::fmt;
use std::cmp::Ordering;
use std::fmt::{Debug, Display, Formatter};
use std::ops::{Add, AddAssign, Div, Mul, Neg, Sub};
use std::str::FromStr;

use bevy::prelude::*;
use bevy::render::renderer::render_system;
use bevy::render::sync_world::RenderEntity;
use bevy::render::{Extract, Render, RenderApp, RenderSystems};
use bevy::state::commands;
use bevy::{
    app::Plugin,
    ecs::component::Component,
    math::{Quat, Vec3},
};
use num_bigint::{BigInt, BigUint, ToBigInt};
use num_traits::{ConstZero, Float, Signed, ToPrimitive};

use crate::interpolated::{RegisterInterpolatable, interpolate};
use crate::lib::big_fixed::BigFixed;
use crate::lib::traits::Lerp;
use crate::lib::vector_3::Vector3;
use crate::main_camera::MainCamera;

#[derive(Component, Clone, Debug)]
pub struct Translation {
    pub value: Vector3<BigFixed>,
}

impl Default for Translation {
    fn default() -> Self {
        Self { value: default() }
    }
}

impl Lerp for Translation {
    fn lerp(&self, rhs: &Self, t: f32) -> Self {
        if t <= 0.0 {
            return self.clone();
        };

        if t >= 1.0 {
            return rhs.clone();
        };

        Translation {
            value: self.value.lerp(&rhs.value, t),
        }
    }
}

#[derive(Component)]
pub struct Scale {
    value: Vec3,
}

impl Default for Scale {
    fn default() -> Self {
        Self {
            value: Default::default(),
        }
    }
}

#[derive(Component, Clone, Debug)]
pub struct Rotation {
    pub value: Quat,
}

impl Default for Rotation {
    fn default() -> Self {
        Self {
            value: Default::default(),
        }
    }
}

impl Lerp for Rotation {
    fn lerp(&self, rhs: &Self, t: f32) -> Self {
        Rotation {
            value: self.value.lerp(rhs.value, t),
        }
    }
}

pub struct TransformPlugin;

impl Plugin for TransformPlugin {
    fn build(&self, app: &mut App) {
        app.register_interpolatable::<Translation>()
            .register_interpolatable::<Rotation>()
            .add_systems(Last, convert_transform);
    }
}

fn convert_transform(
    mut commands: Commands,
    main_camera: Res<MainCamera>,
    camera_q: Query<(Entity, &Translation, &Rotation)>,
    object_q: Query<(Entity, &Translation), Without<Camera>>,
) {
    let main_camera = camera_q.get(main_camera.get());

    let Ok((camera_entity, camera_translation, camera_rotation)) = main_camera else {
        return;
    };

    commands
        .entity(camera_entity)
        .insert(GlobalTransform::from(Transform {
            rotation: camera_rotation.value,
            ..Default::default()
        }));

    for (object_entity, object_translation) in object_q.iter() {
        let position = &object_translation.value - &camera_translation.value;

        if position.x.abs() > f32::MAX.into() {
            continue;
        }

        if position.y.abs() > f32::MAX.into() {
            continue;
        }

        if position.z.abs() > f32::MAX.into() {
            continue;
        }

        commands
            .entity(object_entity)
            .try_insert(GlobalTransform::from(Transform {
                translation: Vec3::from(position),
                ..Default::default()
            }));
    }
}
