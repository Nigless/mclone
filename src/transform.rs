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

use crate::interpolated::{Lerp, RegisterInterpolatable, interpolate};
use crate::main_camera::MainCamera;

const SCALE_FACTOR: u32 = 1_000_000_000;

#[derive(Clone, PartialEq, PartialOrd)]
pub struct BigFixed {
    int: BigInt,
}

impl BigFixed {
    pub const ZERO: Self = BigFixed { int: BigInt::ZERO };

    pub fn sqrt(&self) -> BigFixed {
        let target = &self.int * BigInt::from(SCALE_FACTOR as u64);

        let mut result = target.abs().sqrt();

        if target.is_negative() {
            result = -result
        }

        BigFixed { int: result }
    }
}

impl FromStr for BigFixed {
    type Err = ();

    fn from_str(source: &str) -> Result<Self, Self::Err> {
        let source = source.trim();
        if source.is_empty() {
            return Err(());
        }

        let scale_digits = SCALE_FACTOR.to_string().len() - 1;

        let dot_pos = source.rfind('.').map(|p| source.len() - p - 1).unwrap_or(0);

        let mut int = BigInt::from_str(&source.replace(".", "")).map_err(|_| ())?;

        if dot_pos < scale_digits {
            int *= BigInt::from(10u32).pow((scale_digits - dot_pos) as u32);
        } else if dot_pos > scale_digits {
            int /= BigInt::from(10u32).pow((dot_pos - scale_digits) as u32);
        }

        Ok(BigFixed { int })
    }
}

impl Lerp for BigFixed {
    fn lerp(&self, rhs: &Self, t: f32) -> Self {
        if t <= 0.0 {
            return self.clone();
        };

        if t >= 1.0 {
            return rhs.clone();
        };

        let rhs = rhs.clone();
        let slf = self.clone();

        slf.clone() + BigFixed::from(t) * (rhs - slf)
    }
}

impl Display for BigFixed {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        <BigFixed as Debug>::fmt(self, f)
    }
}

impl Debug for BigFixed {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        let width = SCALE_FACTOR.to_string().len() - 1;
        let int = self.int.to_string();

        let len = int.len();

        let (whole, frac_src) = if len > width {
            let (left, right) = int.split_at(len - width);
            (left.to_string(), right.to_string())
        } else {
            ("0".to_string(), int)
        };

        let frac = format!("{:0>width$}", frac_src, width = width);
        let mut frac = frac.trim_end_matches('0');

        if frac.is_empty() {
            frac = "0"
        }

        write!(f, "{}.{}", whole, frac)
    }
}

impl From<f32> for BigFixed {
    fn from(value: f32) -> Self {
        BigFixed {
            int: BigInt::from((value as f64 * SCALE_FACTOR as f64) as i64),
        }
    }
}

impl From<i32> for BigFixed {
    fn from(value: i32) -> Self {
        BigFixed {
            int: BigInt::from(value as i64 * SCALE_FACTOR as i64),
        }
    }
}

impl Add for BigFixed {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        BigFixed {
            int: self.int + rhs.int,
        }
    }
}

impl AddAssign for BigFixed {
    fn add_assign(&mut self, rhs: Self) {
        self.int += rhs.int;
    }
}

impl Sub for BigFixed {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        BigFixed {
            int: self.int - rhs.int,
        }
    }
}

impl Neg for BigFixed {
    type Output = Self;

    fn neg(self) -> Self::Output {
        BigFixed { int: -self.int }
    }
}

impl Mul for BigFixed {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self::Output {
        BigFixed {
            int: self.int * rhs.int / BigInt::from(SCALE_FACTOR),
        }
    }
}

impl Div for BigFixed {
    type Output = Self;

    fn div(self, rhs: Self) -> Self::Output {
        BigFixed {
            int: self.int / rhs.int,
        }
    }
}

impl From<BigFixed> for f32 {
    fn from(value: BigFixed) -> Self {
        let int = value.int.to_f64();

        let Some(int) = int else {
            if value.int.is_negative() {
                return f32::NEG_INFINITY;
            }

            return f32::INFINITY;
        };

        (int / SCALE_FACTOR as f64) as f32
    }
}

#[derive(Clone, Debug)]
pub struct BigVec3 {
    pub x: BigFixed,
    pub y: BigFixed,
    pub z: BigFixed,
}

impl BigVec3 {
    pub const ZERO: Self = Self {
        x: BigFixed::ZERO,
        y: BigFixed::ZERO,
        z: BigFixed::ZERO,
    };

    pub fn length(&self) -> BigFixed {
        let x = &self.x;
        let y = &self.y;
        let z = &self.z;

        BigFixed::from(
            (x.clone() * x.clone() + y.clone() * y.clone() + z.clone() * z.clone()).sqrt(),
        )
    }
}

impl Display for BigVec3 {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "[{}, {}, {}]", self.x, self.y, self.z)
    }
}

impl Default for BigVec3 {
    fn default() -> Self {
        Self {
            x: BigFixed::ZERO,
            y: BigFixed::ZERO,
            z: BigFixed::ZERO,
        }
    }
}

impl Lerp for BigVec3 {
    fn lerp(&self, rhs: &Self, t: f32) -> Self {
        if t <= 0.0 {
            return self.clone();
        };

        if t >= 1.0 {
            return rhs.clone();
        };

        BigVec3 {
            x: self.x.lerp(&rhs.x, t),
            y: self.y.lerp(&rhs.y, t),
            z: self.z.lerp(&rhs.z, t),
        }
    }
}

impl From<Vec3> for BigVec3 {
    fn from(value: Vec3) -> Self {
        BigVec3 {
            x: BigFixed::from(value.x),
            y: BigFixed::from(value.y),
            z: BigFixed::from(value.z),
        }
    }
}

impl Add for BigVec3 {
    type Output = Self;
    fn add(self, rhs: Self) -> Self {
        BigVec3 {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
            z: self.z + rhs.z,
        }
    }
}

impl AddAssign for BigVec3 {
    fn add_assign(&mut self, rhs: Self) {
        self.x += rhs.x;
        self.y += rhs.y;
        self.z += rhs.z;
    }
}

impl Sub for BigVec3 {
    type Output = Self;
    fn sub(self, other: Self) -> Self {
        BigVec3 {
            x: self.x - other.x,
            y: self.y - other.y,
            z: self.z - other.z,
        }
    }
}

impl Neg for BigVec3 {
    type Output = Self;
    fn neg(self) -> Self {
        BigVec3 {
            x: -self.x,
            y: -self.y,
            z: -self.z,
        }
    }
}

impl Mul<BigVec3> for BigVec3 {
    type Output = Self;
    fn mul(self, other: BigVec3) -> Self {
        BigVec3 {
            x: self.x * other.x,
            y: self.y * other.y,
            z: self.z * other.z,
        }
    }
}

impl Mul<BigFixed> for BigVec3 {
    type Output = Self;
    fn mul(self, other: BigFixed) -> Self {
        BigVec3 {
            x: self.x * other.clone(),
            y: self.y * other.clone(),
            z: self.z * other,
        }
    }
}

impl Div<BigVec3> for BigVec3 {
    type Output = Self;
    fn div(self, other: BigVec3) -> Self {
        BigVec3 {
            x: self.x / other.x,
            y: self.y / other.y,
            z: self.z / other.z,
        }
    }
}

impl From<BigVec3> for Vec3 {
    fn from(value: BigVec3) -> Self {
        Vec3 {
            x: f32::from(value.x),
            y: f32::from(value.y),
            z: f32::from(value.z),
        }
    }
}

#[derive(Component, Clone, Debug)]
pub struct Translation {
    pub value: BigVec3,
}

impl Default for Translation {
    fn default() -> Self {
        Self {
            value: BigVec3::ZERO,
        }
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
        let position = object_translation.value.clone() - camera_translation.value.clone();

        let distance = position.length();

        if distance > f32::MAX.into() {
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
