use std::fmt::Debug;

use bevy::prelude::*;
use bevy::{
    app::Plugin,
    ecs::component::Component,
    math::{Quat, Vec3},
};

use crate::interpolated::RegisterInterpolatable;
use crate::main_camera::MainCamera;
use crate::utils::big_fixed::BigFixed;
use crate::utils::traits::Lerp;
use crate::utils::vector_3::Vector3;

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
            .add_systems(Last, (convert_translation, convert_rotation, convert_scale));
    }
}

fn convert_translation(
    mut commands: Commands,
    main_camera: Res<MainCamera>,
    object_q: Query<(Entity, &Translation, Option<&GlobalTransform>)>,
) {
    let Ok((_, camera_translation, _)) = object_q.get(main_camera.get()) else {
        return;
    };

    for (entity, object_translation, transform) in object_q.iter() {
        let position = &object_translation.value - &camera_translation.value;

        commands
            .entity(entity)
            .try_insert(GlobalTransform::from(Transform {
                translation: Vec3::from(position),
                rotation: transform.map(|t| t.rotation()).unwrap_or_default(),
                scale: transform.map(|t| t.scale()).unwrap_or_default(),
                ..Default::default()
            }))
            .try_remove::<Transform>();
    }
}

fn convert_rotation(
    mut commands: Commands,
    object_q: Query<(Entity, &Rotation, Option<&GlobalTransform>), Changed<Rotation>>,
) {
    for (entity, rotation, transform) in object_q.iter() {
        commands
            .entity(entity)
            .try_insert(GlobalTransform::from(Transform {
                translation: transform.map(|t| t.translation()).unwrap_or_default(),
                rotation: rotation.value,
                scale: transform.map(|t| t.scale()).unwrap_or_default(),
                ..Default::default()
            }))
            .try_remove::<Transform>();
    }
}

fn convert_scale(
    mut commands: Commands,
    object_q: Query<(Entity, &Scale, Option<&GlobalTransform>), Changed<Scale>>,
) {
    for (entity, scale, transform) in object_q.iter() {
        commands
            .entity(entity)
            .try_insert(GlobalTransform::from(Transform {
                translation: transform.map(|t| t.translation()).unwrap_or_default(),
                rotation: transform.map(|t| t.rotation()).unwrap_or_default(),
                scale: scale.value,
                ..Default::default()
            }))
            .try_remove::<Transform>();
    }
}
