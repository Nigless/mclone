use bevy::{
    app::Plugin,
    camera::Camera3d,
    ecs::{entity::Entity, resource::Resource, system::EntityCommands, world::World},
};

#[derive(Resource)]
pub struct MainCamera {
    target: Entity,
}

impl MainCamera {
    pub fn get(&self) -> Entity {
        self.target
    }
}

pub trait SetAsMainCamera {
    fn set_as_main_camera(&mut self) -> &mut Self;
}

impl<'a> SetAsMainCamera for EntityCommands<'a> {
    fn set_as_main_camera(&mut self) -> &mut Self {
        let target = self.id();

        self.insert_if_new(Camera3d::default());

        self.commands().insert_resource(MainCamera { target });

        self
    }
}
