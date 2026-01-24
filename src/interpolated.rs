use std::fmt::{Debug, Display};

use bevy::{
    app::{App, Plugin, PostUpdate},
    ecs::{
        component::{Component, Mutable},
        entity::Entity,
        query::QueryData,
        system::{Commands, Query, Res},
    },
    time::{Fixed, Time},
};

pub trait Lerp {
    fn lerp(&self, rhs: &Self, t: f32) -> Self;
}

#[derive(Component)]
pub struct Interpolated<C: Component + Lerp + Clone> {
    speed: f32,
    component: C,
}

impl<C: Component + Lerp + Clone> Interpolated<C> {
    pub fn new(value: C) -> Self {
        Interpolated {
            speed: 0.1,
            component: value,
        }
    }

    pub fn with_speed(mut self, speed: f32) -> Self {
        self.speed = speed;
        self
    }

    pub fn get(&mut self) -> &mut C {
        &mut self.component
    }
}

pub trait RegisterInterpolatable {
    fn register_interpolatable<C: Component<Mutability = Mutable> + Lerp + Clone>(
        &mut self,
    ) -> &mut Self;
}

impl RegisterInterpolatable for App {
    fn register_interpolatable<C: Component<Mutability = Mutable> + Lerp + Clone>(
        &mut self,
    ) -> &mut Self {
        self.add_systems(PostUpdate, interpolate::<C>)
    }
}

pub fn interpolate<C: Component<Mutability = Mutable> + Lerp + Clone>(
    mut commands: Commands,
    time_fixed: Res<Time<Fixed>>,
    time: Res<Time>,
    entity_q: Query<(Entity, &Interpolated<C>, Option<&mut C>)>,
) {
    let _ = commands;
    for (entity, interpolate, component) in entity_q {
        let Some(mut component) = component else {
            commands
                .entity(entity)
                .insert(interpolate.component.clone());
            continue;
        };

        *component = component.lerp(
            &interpolate.component,
            time.delta_secs() * 1.0 / time_fixed.delta_secs(),
        );
    }
}
