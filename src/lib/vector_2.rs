use bevy::{
    math::{Vec2, Vec3},
    reflect::Reflect,
};
use num_traits::{Float, One, Zero};
use std::ops::{Add, AddAssign, Div, Mul, Neg, Not, Sub};

use crate::lib::traits::{Lerp, Sqrt};

#[derive(Hash, Reflect, Eq, PartialEq, Clone, Debug, Default)]
pub struct Vector2<T> {
    pub x: T,
    pub y: T,
}

impl<T> Vector2<T> {
    pub fn new(x: T, y: T) -> Self {
        Self { x, y }
    }
}

impl<T: One> Vector2<T> {
    pub fn one() -> Self {
        Vector2 {
            x: T::one(),
            y: T::one(),
        }
    }
}

impl<T: Zero> Vector2<T> {
    pub fn zero() -> Self {
        Vector2 {
            x: T::zero(),
            y: T::zero(),
        }
    }
}

impl<T: Zero + One> Vector2<T> {
    pub fn x() -> Self {
        Vector2 {
            x: T::one(),
            y: T::zero(),
        }
    }

    pub fn y() -> Self {
        Vector2 {
            x: T::zero(),
            y: T::one(),
        }
    }
}

impl<T: Zero + One + Neg<Output = T>> Vector2<T> {
    pub fn neg_x() -> Self {
        Vector2 {
            x: -T::one(),
            y: T::zero(),
        }
    }

    pub fn neg_y() -> Self {
        Vector2 {
            x: T::zero(),
            y: -T::one(),
        }
    }
}

impl<T: From<f32>> From<Vec2> for Vector2<T> {
    fn from(value: Vec2) -> Self {
        Vector2 {
            x: T::from(value.x),
            y: T::from(value.y),
        }
    }
}

impl<T: Into<f32>> From<Vector2<T>> for Vec2 {
    fn from(value: Vector2<T>) -> Self {
        Vec2 {
            x: value.x.into(),
            y: value.y.into(),
        }
    }
}

impl<T: Lerp> Lerp for Vector2<T> {
    fn lerp(&self, rhs: &Self, t: f32) -> Self {
        Vector2 {
            x: self.x.lerp(&rhs.x, t),
            y: self.y.lerp(&rhs.y, t),
        }
    }
}

impl<T> Vector2<T>
where
    for<'a> &'a T: Mul<Output = T>,
    T: Add<Output = T> + Sqrt,
{
    pub fn length(&self) -> T {
        let x = &self.x;
        let y = &self.y;

        return (x * x + y * y).sqrt();
    }
}

impl<T: Add<Output = T>> Add for Vector2<T> {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Self {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}

impl<T: AddAssign<T>> AddAssign for Vector2<T> {
    fn add_assign(&mut self, rhs: Self) {
        self.x += rhs.x;
        self.y += rhs.y;
    }
}

impl<T: Sub<Output = T>> Sub for Vector2<T> {
    type Output = Self;

    fn sub(self, other: Self) -> Self {
        Vector2 {
            x: self.x - other.x,
            y: self.y - other.y,
        }
    }
}

impl<'a, T> Sub for &'a Vector2<T>
where
    &'a T: 'a + Sub<&'a T, Output = T>,
{
    type Output = Vector2<T>;

    fn sub(self, other: Self) -> Self::Output {
        Vector2 {
            x: &self.x - &other.x,
            y: &self.y - &other.y,
        }
    }
}

impl<T: Neg<Output = T>> Neg for Vector2<T> {
    type Output = Self;
    fn neg(self) -> Self {
        Vector2 {
            x: -self.x,
            y: -self.y,
        }
    }
}

impl<T: Mul<Output = T>> Mul<Vector2<T>> for Vector2<T> {
    type Output = Self;
    fn mul(self, other: Vector2<T>) -> Self {
        Vector2 {
            x: self.x * other.x,
            y: self.y * other.y,
        }
    }
}

impl<T: Div<Output = T>> Div<Vector2<T>> for Vector2<T> {
    type Output = Self;
    fn div(self, other: Vector2<T>) -> Self {
        Vector2 {
            x: self.x / other.x,
            y: self.y / other.y,
        }
    }
}
