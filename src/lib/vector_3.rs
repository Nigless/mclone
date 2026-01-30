use bevy::{math::Vec3, reflect::Reflect};
use num_traits::{Float, One, Zero};
use std::ops::{Add, AddAssign, Div, Mul, Neg, Not, Sub};

use crate::lib::traits::{Lerp, Sqrt};

#[derive(Hash, Reflect, Eq, PartialEq, Clone, Debug, Default, Copy)]
pub struct Vector3<T> {
    pub x: T,
    pub y: T,
    pub z: T,
}

impl<T> Vector3<T> {
    pub fn new(x: T, y: T, z: T) -> Self {
        Self { x, y, z }
    }
}

impl<T: One> Vector3<T> {
    pub fn one() -> Self {
        Vector3 {
            x: T::one(),
            y: T::one(),
            z: T::one(),
        }
    }
}

impl<T: Zero> Vector3<T> {
    pub fn zero() -> Self {
        Vector3 {
            x: T::zero(),
            y: T::zero(),
            z: T::zero(),
        }
    }
}

impl<T: Zero + One> Vector3<T> {
    pub fn x() -> Self {
        Vector3 {
            x: T::one(),
            y: T::zero(),
            z: T::zero(),
        }
    }

    pub fn y() -> Self {
        Vector3 {
            x: T::zero(),
            y: T::one(),
            z: T::zero(),
        }
    }

    pub fn z() -> Self {
        Vector3 {
            x: T::zero(),
            y: T::zero(),
            z: T::one(),
        }
    }
}

impl<T: Zero + One + Neg<Output = T>> Vector3<T> {
    pub fn neg_x() -> Self {
        Vector3 {
            x: -T::one(),
            y: T::zero(),
            z: T::zero(),
        }
    }

    pub fn neg_y() -> Self {
        Vector3 {
            x: T::zero(),
            y: -T::one(),
            z: T::zero(),
        }
    }

    pub fn neg_z() -> Self {
        Vector3 {
            x: T::zero(),
            y: T::zero(),
            z: -T::one(),
        }
    }
}

impl<T: From<f32>> From<Vec3> for Vector3<T> {
    fn from(value: Vec3) -> Self {
        Vector3 {
            x: T::from(value.x),
            y: T::from(value.y),
            z: T::from(value.z),
        }
    }
}

impl<T: Into<f32>> From<Vector3<T>> for Vec3 {
    fn from(value: Vector3<T>) -> Self {
        Vec3 {
            x: value.x.into(),
            y: value.y.into(),
            z: value.z.into(),
        }
    }
}

impl<T: Lerp> Lerp for Vector3<T> {
    fn lerp(&self, rhs: &Self, t: f32) -> Self {
        Vector3 {
            x: self.x.lerp(&rhs.x, t),
            y: self.y.lerp(&rhs.y, t),
            z: self.z.lerp(&rhs.z, t),
        }
    }
}

impl<T> Vector3<T>
where
    for<'a> &'a T: Mul<Output = T>,
    T: Add<Output = T> + Sqrt,
{
    pub fn length(&self) -> T {
        let x = &self.x;
        let y = &self.y;
        let z = &self.z;

        return (x * x + y * y + z * z).sqrt();
    }
}

impl<T: Add<Output = T>> Add for Vector3<T> {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Self {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
            z: self.z + rhs.z,
        }
    }
}

impl<T: AddAssign<T>> AddAssign for Vector3<T> {
    fn add_assign(&mut self, rhs: Self) {
        self.x += rhs.x;
        self.y += rhs.y;
        self.z += rhs.z;
    }
}

impl<T: Sub<Output = T>> Sub for Vector3<T> {
    type Output = Self;

    fn sub(self, other: Self) -> Self {
        Vector3 {
            x: self.x - other.x,
            y: self.y - other.y,
            z: self.z - other.z,
        }
    }
}

impl<'a, T> Sub for &'a Vector3<T>
where
    &'a T: 'a + Sub<&'a T, Output = T>,
{
    type Output = Vector3<T>;

    fn sub(self, other: Self) -> Self::Output {
        Vector3 {
            x: &self.x - &other.x,
            y: &self.y - &other.y,
            z: &self.z - &other.z,
        }
    }
}

impl<T: Neg<Output = T>> Neg for Vector3<T> {
    type Output = Self;
    fn neg(self) -> Self {
        Vector3 {
            x: -self.x,
            y: -self.y,
            z: -self.z,
        }
    }
}

impl<T: Mul<Output = T>> Mul<Vector3<T>> for Vector3<T> {
    type Output = Self;
    fn mul(self, other: Vector3<T>) -> Self {
        Vector3 {
            x: self.x * other.x,
            y: self.y * other.y,
            z: self.z * other.z,
        }
    }
}

impl<T> Mul<&T> for Vector3<T>
where
    for<'a> &'a T: Mul<Output = T>,
{
    type Output = Self;
    fn mul(self, other: &T) -> Self {
        Vector3 {
            x: &self.x * &other,
            y: &self.y * &other,
            z: &self.z * &other,
        }
    }
}

impl<T: Div<Output = T>> Div<Vector3<T>> for Vector3<T> {
    type Output = Self;
    fn div(self, other: Vector3<T>) -> Self {
        Vector3 {
            x: self.x / other.x,
            y: self.y / other.y,
            z: self.z / other.z,
        }
    }
}
