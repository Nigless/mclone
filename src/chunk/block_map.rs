use std::{any::TypeId, collections::HashMap};

use bevy::{
    app::{App, Plugin},
    asset::AssetServer,
    ecs::{reflect::ReflectResource, resource::Resource, world::World},
    reflect::Reflect,
    utils::default,
};

use crate::chunk::{
    TextureId,
    texture_map::{TextureMap, TextureMapPlugin},
};

pub struct BlockResolver<'a> {
    world: &'a mut World,
}

impl<'a> BlockResolver<'a> {
    pub fn load_texture(&mut self, path: &str) -> TextureId {
        let handle = { self.world.resource::<AssetServer>().load(path.to_string()) };

        let map = &mut self.world.resource_mut::<TextureMap>();

        let id = TextureId(map.len() as u16);

        map.push(handle);

        id
    }
}

pub trait Block {
    fn props(resolver: BlockResolver) -> BlockProperties;
}

#[derive(Reflect, Clone, Debug)]
pub struct BlockProperties {
    pub is_solid: bool,
    pub texture: Option<TextureId>,
}

#[derive(Hash, Eq, PartialEq, Clone, Copy, Debug)]
pub struct BlockId(pub u16);

#[derive(Resource, Reflect, Clone, Debug)]
#[reflect(Resource)]
pub struct BlockMap {
    type_to_id: HashMap<TypeId, (u16, BlockProperties)>,
    id_to_type: HashMap<u16, TypeId>,
}

impl BlockMap {
    pub fn new() -> Self {
        BlockMap {
            type_to_id: default(),
            id_to_type: default(),
        }
    }

    pub fn register<T: 'static>(&mut self, props: BlockProperties) {
        let id = self.type_to_id.len() as u16;

        self.type_to_id.insert(TypeId::of::<T>(), (id, props));

        self.id_to_type.insert(id, TypeId::of::<T>());
    }

    pub fn get_id<T: 'static>(&self) -> Option<BlockId> {
        self.type_to_id
            .get(&TypeId::of::<T>())
            .map(|id| BlockId(id.0))
    }

    pub fn get_properties<T: 'static>(&self) -> Option<&BlockProperties> {
        self.type_to_id
            .get(&TypeId::of::<T>())
            .map(|(_, props)| props)
    }

    pub fn get_properties_by_id(&self, id: BlockId) -> Option<&BlockProperties> {
        let Some(type_id) = self.id_to_type.get(&id.0) else {
            return None;
        };

        self.type_to_id.get(type_id).map(|(_, props)| props)
    }
}

pub trait RegisterBlock {
    fn register_block<T: Block + 'static>(&mut self) -> &mut Self;
}

impl RegisterBlock for App {
    fn register_block<T: Block + 'static>(&mut self) -> &mut Self {
        let props = T::props(BlockResolver {
            world: self.world_mut(),
        });

        self.world_mut()
            .resource_mut::<BlockMap>()
            .register::<T>(props);

        self
    }
}

pub struct BlockMapPlugin;

impl Plugin for BlockMapPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(TextureMapPlugin)
            .insert_resource(BlockMap::new());
    }
}
