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
        query::{With, Without},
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
    tasks::{AsyncComputeTaskPool, Task, TaskPool, futures_lite::future},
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
pub struct ChunkGenerationReady(Option<ChunkData>);

impl ChunkGenerationReady {
    pub fn new(data: ChunkData) -> Self {
        Self(Some(data))
    }
}

#[derive(Component)]
pub struct ChunkMeshingPending(pub Task<(VoxelMesh, Vec<(Entity, ChunkData)>)>);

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
        .add_systems(
            FixedFirst,
            (start_mesh_generating, complete_mesh_generating),
        )
        .insert_asset::<ChunkMaterialAsset>();
    }
}

fn start_mesh_generating(
    mut commands: Commands,
    chunk_q: Query<(Entity, &Chunk), (Without<ChunkMeshingReady>, Without<ChunkMeshingPending>)>,
    mut generated_chunk_q: Query<&mut ChunkGenerationReady>,
    generator: Res<Generator>,
    block_map: Res<BlockMap>,
    pending_chunks_q: Query<(), With<ChunkMeshingPending>>,
) {
    let mut task_count = pending_chunks_q.count();

    if task_count >= 20 {
        return;
    }

    let data = generator.priority.iter().flatten().filter_map(|entity| {
        let (entity, chunk) = chunk_q.get(*entity).ok()?;

        let pos = chunk.pos;

        let data: Option<Vec<_>> = [
            pos,
            pos + Vector3::x(),
            pos - Vector3::x(),
            pos + Vector3::y(),
            pos - Vector3::y(),
            pos + Vector3::z(),
            pos - Vector3::z(),
        ]
        .into_iter()
        .map(|pos| {
            let Some(entity) = generator.get_chunk(pos.x, pos.y, pos.z) else {
                return None;
            };

            let Some(chunk) = generated_chunk_q.get(entity).ok() else {
                return None;
            };

            let Some(_) = &chunk.0 else {
                return None;
            };

            Some(entity)
        })
        .collect();

        let data: Vec<_> = data?
            .into_iter()
            .map(|e| (e, generated_chunk_q.get_mut(e).unwrap().0.take().unwrap()))
            .collect();

        return Some((entity, data));
    });

    for (target, data) in data {
        let block_map = block_map.clone();

        let pool = AsyncComputeTaskPool::get();
        let task = pool.spawn(async move {
            let matrix = ChunkMatrix {
                target: &data[0].1,
                x: &data[1].1,
                neg_x: &data[2].1,
                y: &data[3].1,
                neg_y: &data[4].1,
                z: &data[5].1,
                neg_z: &data[6].1,
            };

            (OverlappingMeshBuilder.build_mesh(&block_map, matrix), data)
        });

        commands
            .entity(target)
            .try_insert(ChunkMeshingPending(task));

        if task_count >= 20 {
            return;
        }

        task_count += 1;
    }
}

fn complete_mesh_generating(
    mut commands: Commands,
    chunk_q: Query<(Entity, &mut ChunkMeshingPending)>,
    mut meshes: ResMut<Assets<Mesh>>,
    materials: Res<AssetCollection<StandardMaterial>>,
) {
    for (entity, mut meshing) in chunk_q {
        let Some((mesh, data)) = future::block_on(future::poll_once(&mut meshing.0)) else {
            continue;
        };

        for (entity, data) in data {
            commands
                .entity(entity)
                .try_insert(ChunkGenerationReady::new(data));
        }

        commands
            .entity(entity)
            .try_remove::<ChunkMeshingPending>()
            .try_insert((
                ChunkMeshingReady(mesh.clone()),
                Mesh3d(meshes.add(Mesh::from(mesh))),
                MeshMaterial3d(materials.get::<ChunkMaterialAsset>()),
            ));
    }
}
