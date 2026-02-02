use bevy::{
    app::{App, Plugin},
    asset::{Asset, AssetApp, Assets, Handle},
    ecs::resource::Resource,
    mesh::Mesh,
    pbr::StandardMaterial,
    platform::collections::HashMap,
    utils::default,
};
use bevy_inspector_egui::egui::util::id_type_map::TypeId;

pub trait AssetRef {
    type Output: Asset;

    fn get() -> Self::Output;
}

#[derive(Resource)]
pub struct AssetCollection<T: Asset> {
    handles: HashMap<TypeId, Handle<T>>,
}

impl<T: Asset> AssetCollection<T> {
    fn new() -> Self {
        AssetCollection { handles: default() }
    }

    pub fn get<I: 'static + AssetRef>(&self) -> Handle<T> {
        let type_id = TypeId::of::<I>();

        self.handles.get(&type_id).unwrap().clone()
    }

    fn insert<I: 'static + AssetRef>(&mut self, handle: Handle<T>) {
        let type_id = TypeId::of::<I>();

        self.handles.insert(type_id, handle);
    }
}

pub trait RegisterAsset {
    fn register_asset<T: Asset>(&mut self) -> &mut Self;
}

impl RegisterAsset for App {
    fn register_asset<T: Asset>(&mut self) -> &mut Self {
        self.init_asset::<T>()
            .insert_resource(AssetCollection::<T>::new())
    }
}

pub trait InsertAsset<T: Asset> {
    fn insert_asset<I: AssetRef<Output = T> + 'static>(&mut self) -> &mut Self;
}

impl<T: Asset> InsertAsset<T> for App {
    fn insert_asset<I: AssetRef<Output = T> + 'static>(&mut self) -> &mut Self {
        let mut assets = self.world_mut().resource_mut::<Assets<T>>();

        let handle = assets.add(I::get());

        self.world_mut()
            .resource_mut::<AssetCollection<T>>()
            .insert::<I>(handle);

        self
    }
}

pub struct AssetCollectionPlugin;

impl Plugin for AssetCollectionPlugin {
    fn build(&self, app: &mut App) {
        app.register_asset::<StandardMaterial>()
            .register_asset::<Mesh>();
    }
}
