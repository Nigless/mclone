use std::any::{TypeId, type_name};

use bevy::{
    app::{App, Plugin},
    asset::{Asset, AssetApp, Assets, Handle},
    ecs::{reflect::ReflectResource, resource::Resource, world::World},
    image::Image,
    mesh::Mesh,
    pbr::StandardMaterial,
    platform::collections::HashMap,
    reflect::Reflect,
    utils::default,
};

pub trait AssetRef {
    type Asset: Asset;
}

pub trait AssetBuilder: AssetRef {
    fn build(resolve: AssetResolver) -> Self::Asset;
}

#[derive(Resource, Reflect)]
#[reflect(Resource)]
pub struct AssetCollection<T: Asset> {
    handles: HashMap<TypeId, Handle<T>>,
}

impl<T: Asset> AssetCollection<T> {
    fn new() -> Self {
        AssetCollection { handles: default() }
    }

    pub fn get<I: AssetRef<Asset = T> + 'static>(&self) -> Handle<T> {
        let type_id = TypeId::of::<I>();

        self.handles
            .get(&type_id)
            .expect(&format!(
                "no assets found with this ref {:?}",
                type_name::<I>()
            ))
            .clone()
    }

    pub fn try_get<I: AssetRef<Asset = T> + 'static>(&self) -> Option<Handle<T>> {
        let type_id = TypeId::of::<I>();

        self.handles.get(&type_id).cloned()
    }

    pub fn insert<I: AssetRef<Asset = T> + 'static>(&mut self, handle: Handle<T>) {
        let type_id = TypeId::of::<I>();

        self.handles.insert(type_id, handle);
    }
}

pub struct AssetResolver<'a> {
    world: &'a mut World,
}

impl<'a> AssetResolver<'a> {
    pub fn get<I: AssetRef + 'static>(&self) -> Handle<I::Asset> {
        self.world
            .resource::<AssetCollection<I::Asset>>()
            .get::<I>()
    }

    pub fn get_lazy<I: AssetRef + 'static>(&mut self) -> Handle<I::Asset> {
        if !self.world.contains_resource::<AssetCollection<I::Asset>>() {
            self.world
                .insert_resource(AssetCollection::<I::Asset>::new());
        }

        let mut collection = self.world.resource_mut::<AssetCollection<I::Asset>>();

        if let Some(handle) = collection.try_get::<I>() {
            return handle;
        }

        let handle = Handle::default();

        collection.insert::<I>(handle.clone());

        handle
    }
}

pub trait RegisterAsset {
    fn register_collection<T: Asset>(&mut self) -> &mut Self;
}

impl RegisterAsset for App {
    fn register_collection<T: Asset>(&mut self) -> &mut Self {
        if !self.world().contains_resource::<Assets<T>>() {
            self.init_asset::<T>();
        }

        if !self.world().contains_resource::<AssetCollection<T>>() {
            self.insert_resource(AssetCollection::<T>::new())
                .register_type::<AssetCollection<T>>();
        }

        self
    }
}

pub trait InsertAsset {
    fn insert_asset<R: AssetBuilder + 'static>(&mut self) -> &mut Self;
    fn insert_asset_value<R: AssetRef + 'static>(&mut self, value: R::Asset) -> &mut Self;
}

impl InsertAsset for App {
    fn insert_asset<R: AssetBuilder + 'static>(&mut self) -> &mut Self {
        let asset = R::build(AssetResolver {
            world: self.world_mut(),
        });

        self.insert_asset_value::<R>(asset)
    }

    fn insert_asset_value<R: AssetRef + 'static>(&mut self, value: R::Asset) -> &mut Self {
        let mut assets = self.world_mut().resource_mut::<Assets<R::Asset>>();

        let handle = assets.add(value);

        if let Some(mut collection) = self
            .world_mut()
            .get_resource_mut::<AssetCollection<R::Asset>>()
        {
            collection.insert::<R>(handle);
            return self;
        }

        let mut collection = AssetCollection::<R::Asset>::new();
        collection.insert::<R>(handle);

        self.insert_resource(collection);

        self
    }
}

pub struct AssetCollectionPlugin;

impl Plugin for AssetCollectionPlugin {
    fn build(&self, app: &mut App) {
        app.register_collection::<StandardMaterial>()
            .register_collection::<Mesh>()
            .register_collection::<Image>();
    }
}
