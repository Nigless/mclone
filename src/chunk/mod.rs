use std::{
    any::{Any, TypeId},
    collections::HashMap,
    marker::PhantomData,
    sync::{Arc, RwLock},
};

use bevy::{
    app::{App, FixedFirst, Plugin, PostStartup, Startup},
    asset::{Asset, Assets, RenderAssetUsages},
    camera::visibility::Visibility,
    color::{Color, Srgba, palettes::basic},
    ecs::{
        component::Component,
        entity::{self, Entity},
        event::Event,
        lifecycle::Add,
        name::Name,
        observer::On,
        query::Without,
        reflect::ReflectResource,
        resource::Resource,
        system::{Commands, Query, Res, ResMut, command},
        world::World,
    },
    gizmos::{self, GizmoAsset, retained::Gizmo},
    math::{
        Vec3,
        primitives::{self, Capsule3d, Cuboid, Line3d},
    },
    mesh::{Indices, Mesh, Mesh3d, PrimitiveTopology},
    pbr::{MeshMaterial3d, StandardMaterial, wireframe::WireframeConfig},
    platform::collections::HashSet,
    reflect::Reflect,
    render::{render_resource::Buffer, renderer::RenderDevice, storage::ShaderStorageBuffer},
    state::commands,
    tasks::{Task, TaskPool, futures_lite::future},
    transform::components::Transform,
    utils::default,
};
pub mod mesh_builder;
pub mod simple_mesh_builder;
use crate::{
    asset_collection::{AssetCollection, AssetRef, InsertAsset},
    chunk::{
        mesh_builder::{ChunkMatrix, Direction, MeshBuilder, VoxelMesh},
        overlapping_mesh_builder::OverlappingMeshBuilder,
    },
    generator::{self, Generator},
    lib::vector_3::Vector3,
    transform::Translation,
};

mod overlapping_mesh_builder;

struct ChunkMaterialAsset;

impl AssetRef for ChunkMaterialAsset {
    type Output = StandardMaterial;

    fn get() -> Self::Output {
        StandardMaterial {
            base_color: Color::Srgba(Srgba::rgb(0.8, 0.8, 0.8)),
            perceptual_roughness: 0.0,
            ior: 0.0,
            reflectance: 0.0,
            ..Default::default()
        }
    }
}

pub struct AirBlock;

pub struct StoneBlock;

#[derive(Reflect, Clone)]
pub struct BlockProperties {
    is_solid: bool,
}

#[derive(Hash, Eq, PartialEq, Clone, Copy, Debug)]
pub struct BlockId(u16);

#[derive(Resource, Reflect, Clone)]
#[reflect(Resource)]
pub struct BlockMap {
    type_to_id: HashMap<TypeId, (u16, BlockProperties)>,
    id_to_type: HashMap<u16, TypeId>,
}

impl BlockMap {
    fn new() -> Self {
        BlockMap {
            type_to_id: default(),
            id_to_type: default(),
        }
    }

    fn register<T: 'static>(mut self, props: BlockProperties) -> Self {
        let id = self.type_to_id.len() as u16;

        self.type_to_id.insert(TypeId::of::<T>(), (id, props));

        self.id_to_type.insert(id, TypeId::of::<T>());

        self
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

pub const CHUNK_HEIGHT: usize = 32;
pub const CHUNK_CAPACITY: usize = CHUNK_HEIGHT * CHUNK_HEIGHT * CHUNK_HEIGHT;

#[derive(Component, Clone, Reflect, Debug)]
#[require(Name::new("chunk"))]
#[require(Visibility)]
pub struct Chunk {
    pub pos: Vector3<i128>,
}

impl Chunk {
    pub fn new(x: i128, y: i128, z: i128) -> Self {
        Chunk {
            pos: Vector3 { x, y, z },
        }
    }
}

#[derive(Debug)]
pub struct ChunkData {
    data: [u16; CHUNK_CAPACITY],
}

impl ChunkData {
    fn index(x: u8, y: u8, z: u8) -> usize {
        let x = x as usize;
        let y = y as usize;
        let z = z as usize;

        x + y * CHUNK_HEIGHT + z * CHUNK_HEIGHT * CHUNK_HEIGHT
    }

    pub fn filled(get_block: impl Fn(u8, u8, u8) -> BlockId) -> Self {
        let mut chunk = ChunkData {
            data: [0; CHUNK_CAPACITY],
        };

        for x in 0..CHUNK_HEIGHT as u8 {
            for y in 0..CHUNK_HEIGHT as u8 {
                for z in 0..CHUNK_HEIGHT as u8 {
                    chunk.data[Self::index(x, y, z)] = get_block(x, y, z).0;
                }
            }
        }

        chunk
    }

    pub fn get_block(&self, x: u8, y: u8, z: u8) -> BlockId {
        BlockId(self.data[Self::index(x, y, z)])
    }

    pub fn slice_x(&self, shift: u8) -> [BlockId; CHUNK_HEIGHT * CHUNK_HEIGHT] {
        let x = shift;
        let mut slice = [BlockId(0); CHUNK_HEIGHT * CHUNK_HEIGHT];
        let mut idx = 0;

        for z in 0..CHUNK_HEIGHT as u8 {
            for y in 0..CHUNK_HEIGHT as u8 {
                slice[idx] = BlockId(self.data[Self::index(x, y, z)]);
                idx += 1;
            }
        }
        slice
    }

    pub fn slice_y(&self, shift: u8) -> [BlockId; CHUNK_HEIGHT * CHUNK_HEIGHT] {
        let y = shift;
        let mut slice = [BlockId(0); CHUNK_HEIGHT * CHUNK_HEIGHT];
        let mut idx = 0;

        for z in 0..CHUNK_HEIGHT as u8 {
            for x in 0..CHUNK_HEIGHT as u8 {
                slice[idx] = BlockId(self.data[Self::index(x, y, z)]);
                idx += 1;
            }
        }
        slice
    }

    pub fn slice_z(&self, shift: u8) -> [BlockId; CHUNK_HEIGHT * CHUNK_HEIGHT] {
        let z = shift;
        let mut slice = [BlockId(0); CHUNK_HEIGHT * CHUNK_HEIGHT];
        let mut idx = 0;

        for y in 0..CHUNK_HEIGHT as u8 {
            for x in 0..CHUNK_HEIGHT as u8 {
                slice[idx] = BlockId(self.data[Self::index(x, y, z)]);
                idx += 1;
            }
        }
        slice
    }
}

#[derive(Component)]
pub struct ChunkGenerationPending(pub Task<ChunkData>);

#[derive(Component)]
pub struct ChunkGenerationReady(pub ChunkData);

#[derive(Component)]
pub struct ChunkMeshingPending(pub Task<(ChunkData, VoxelMesh)>);

#[derive(Component)]
pub struct ChunkMeshingReady(VoxelMesh);

pub struct ChunkPlugin;

impl Plugin for ChunkPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(
            BlockMap::new()
                .register::<AirBlock>(BlockProperties { is_solid: false })
                .register::<StoneBlock>(BlockProperties { is_solid: true }),
        )
        .add_systems(FixedFirst, generate_mesh)
        .insert_asset::<ChunkMaterialAsset>();
    }
}

fn generate_mesh<'a>(
    mut commands: Commands,
    chunk_q: Query<(Entity, &Chunk), Without<ChunkMeshingReady>>,
    chunk_generated_q: Query<&ChunkGenerationReady>,
    block_map: Res<BlockMap>,
    mut meshes: ResMut<Assets<Mesh>>,
    materials: Res<AssetCollection<StandardMaterial>>,
    generator: Res<Generator>,
) {
    let chunks = chunk_q.iter().filter_map(|(entity, chunk)| {
        let pos = &chunk.pos;

        let get_chunk = |x: i128, y: i128, z: i128| {
            generator
                .get_chunk(x, y, z)
                .and_then(|entity| chunk_generated_q.get(entity).ok().map(|q| &q.0))
        };

        let matrix = ChunkMatrix {
            target: get_chunk(pos.x, pos.y, pos.z)?,
            x: get_chunk(pos.x + 1, pos.y, pos.z)?,
            neg_x: get_chunk(pos.x - 1, pos.y, pos.z)?,
            y: get_chunk(pos.x, pos.y + 1, pos.z)?,
            neg_y: get_chunk(pos.x, pos.y - 1, pos.z)?,
            z: get_chunk(pos.x, pos.y, pos.z + 1)?,
            neg_z: get_chunk(pos.x, pos.y, pos.z - 1)?,
        };

        return Some((entity, matrix));
    });

    let pool = TaskPool::new();
    let results = pool.scope(|s| {
        let block_map = &block_map;

        for (entity, matrix) in chunks.take(8) {
            s.spawn(async move { (entity, OverlappingMeshBuilder.build_mesh(block_map, matrix)) })
        }
    });

    for (entity, mesh) in results {
        commands.entity(entity).insert((
            Mesh3d(meshes.add(Mesh::from(mesh.clone()))),
            MeshMaterial3d(materials.get::<ChunkMaterialAsset>()),
            ChunkMeshingReady(mesh),
        ));
    }
}
