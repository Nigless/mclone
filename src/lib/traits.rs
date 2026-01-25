use bevy::log::tracing_subscriber::filter::targets;

pub trait Lerp {
    fn lerp(&self, rhs: &Self, t: f32) -> Self;
}

pub trait Sqrt {
    fn sqrt(&self) -> Self;
}
