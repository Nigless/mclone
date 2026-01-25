use std::{
    any::{Any, TypeId},
    collections::HashMap,
    marker::PhantomData,
    sync::{Arc, RwLock},
};

use bevy::{
    app::{App, Plugin, PostStartup, Startup},
    asset::{Asset, Assets, RenderAssetUsages},
    color::{Color, Srgba, palettes::basic},
    ecs::{
        component::Component,
        entity::{self, Entity},
        event::Event,
        lifecycle::Add,
        name::Name,
        observer::On,
        reflect::ReflectResource,
        resource::Resource,
        system::{Commands, Query, Res, ResMut, command},
    },
    gizmos::{self, GizmoAsset, retained::Gizmo},
    math::{Vec3, primitives::Cuboid},
    mesh::{Indices, Mesh, Mesh3d, PrimitiveTopology},
    pbr::{MeshMaterial3d, StandardMaterial, wireframe::WireframeConfig},
    reflect::Reflect,
    state::commands,
    tasks::TaskPool,
    transform::components::Transform,
    utils::default,
};

pub mod mesh_builder;
pub mod simple_mesh_builder;
use crate::{
    chunk::{
        mesh_builder::{ChunkMatrix, MeshBuilder},
        overlapping_mesh_builder::OverlappingMeshBuilder,
    },
    generator::{self, Generator},
    lib::vector_3::Vector3,
    transform::Translation,
};

mod overlapping_mesh_builder;
pub struct AirBlock;

pub struct StoneBlock;

#[derive(Reflect)]
pub struct BlockProperties {
    is_solid: bool,
}

#[derive(Hash, Eq, PartialEq, Clone, Copy, Debug)]
pub struct BlockId(u16);

#[derive(Resource, Reflect)]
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
pub struct Chunk {
    pos: Vector3<i16>,
    blocks: [u16; CHUNK_CAPACITY],
}

impl Chunk {
    pub fn new(x: i16, y: i16, z: i16) -> Self {
        Self {
            pos: Vector3 { x, y, z },
            blocks: [0; CHUNK_CAPACITY],
        }
    }

    fn index(x: u16, y: u16, z: u16) -> usize {
        let x = x as usize;
        let y = y as usize;
        let z = z as usize;

        x + y * CHUNK_HEIGHT + z * CHUNK_HEIGHT * CHUNK_HEIGHT
    }

    fn set_block(&mut self, x: u16, y: u16, z: u16, id: BlockId) {
        self.blocks[Self::index(x, y, z)] = id.0;
    }

    fn get_block(&self, x: u16, y: u16, z: u16) -> BlockId {
        let id = self.blocks[Self::index(x, y, z)];

        BlockId(id)
    }

    pub fn filled(mut self, get_block: impl Fn(i16, i16, i16) -> BlockId) -> Self {
        for x in 0..CHUNK_HEIGHT as u16 {
            for y in 0..CHUNK_HEIGHT as u16 {
                for z in 0..CHUNK_HEIGHT as u16 {
                    let abs_x = x as i16 + self.pos.x * CHUNK_HEIGHT as i16;
                    let abs_y = y as i16 + self.pos.y * CHUNK_HEIGHT as i16;
                    let abs_z = z as i16 + self.pos.z * CHUNK_HEIGHT as i16;

                    self.set_block(x, y, z, get_block(abs_x, abs_y, abs_z));
                }
            }
        }

        self
    }

    pub fn slice_x(&self, shift: u16) -> [BlockId; CHUNK_HEIGHT * CHUNK_HEIGHT] {
        let x = shift;
        let mut slice = [BlockId(0); CHUNK_HEIGHT * CHUNK_HEIGHT];
        let mut idx = 0;

        for z in 0..CHUNK_HEIGHT as u16 {
            for y in 0..CHUNK_HEIGHT as u16 {
                slice[idx] = BlockId(self.blocks[Self::index(x, y, z)]);
                idx += 1;
            }
        }
        slice
    }

    pub fn slice_y(&self, shift: u16) -> [BlockId; CHUNK_HEIGHT * CHUNK_HEIGHT] {
        let y = shift;
        let mut slice = [BlockId(0); CHUNK_HEIGHT * CHUNK_HEIGHT];
        let mut idx = 0;

        for z in 0..CHUNK_HEIGHT as u16 {
            for x in 0..CHUNK_HEIGHT as u16 {
                slice[idx] = BlockId(self.blocks[Self::index(x, y, z)]);
                idx += 1;
            }
        }
        slice
    }

    pub fn slice_z(&self, shift: u16) -> [BlockId; CHUNK_HEIGHT * CHUNK_HEIGHT] {
        let z = shift;
        let mut slice = [BlockId(0); CHUNK_HEIGHT * CHUNK_HEIGHT];
        let mut idx = 0;

        for y in 0..CHUNK_HEIGHT as u16 {
            for x in 0..CHUNK_HEIGHT as u16 {
                slice[idx] = BlockId(self.blocks[Self::index(x, y, z)]);
                idx += 1;
            }
        }
        slice
    }
}

pub struct ChunkPlugin;

impl Plugin for ChunkPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(
            BlockMap::new()
                .register::<AirBlock>(BlockProperties { is_solid: false })
                .register::<StoneBlock>(BlockProperties { is_solid: true }),
        )
        .add_systems(PostStartup, (debug_chunk, generate_mesh));
    }
}

fn debug_chunk(
    mut commands: Commands,
    chunk_q: Query<(Entity, &Translation)>,
    mut gizmo_assets: ResMut<Assets<GizmoAsset>>,
) {
    let mut gizmo = GizmoAsset::default();

    gizmo.cuboid(
        Transform {
            scale: Vec3::ONE * CHUNK_HEIGHT as f32,
            ..default()
        },
        basic::RED,
    );

    let handle = gizmo_assets.add(gizmo);

    for (entity, translation) in chunk_q {
        commands.entity(entity).with_child((
            Gizmo {
                handle: handle.clone(),
                ..default()
            },
            translation.clone(),
        ));
    }
}

fn generate_mesh<'a>(
    mut commands: Commands,
    chunk_q: Query<(Entity, &Chunk)>,
    block_map: Res<BlockMap>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    generator: Res<Generator>,
) {
    let chunks: Vec<Option<ChunkMatrix>> = chunk_q
        .iter()
        .map(|(_, chunk)| {
            let pos = &chunk.pos;

            let get_chunk = |x: i16, y: i16, z: i16| {
                generator
                    .get_chunk(x, y, z)
                    .and_then(|entity| chunk_q.get(entity).ok().map(|q| q.1))
            };

            let matrix = ChunkMatrix {
                target: chunk,
                x: get_chunk(pos.x + 1, pos.y, pos.z)?,
                neg_x: get_chunk(pos.x - 1, pos.y, pos.z)?,
                y: get_chunk(pos.x, pos.y + 1, pos.z)?,
                neg_y: get_chunk(pos.x, pos.y - 1, pos.z)?,
                z: get_chunk(pos.x, pos.y, pos.z + 1)?,
                neg_z: get_chunk(pos.x, pos.y, pos.z - 1)?,
            };

            return Some(matrix);
        })
        .collect();

    let pool = TaskPool::new();
    let mut results = pool.scope(|s| {
        for matrix in chunks.into_iter() {
            s.spawn(async {
                Some(Mesh::from(
                    OverlappingMeshBuilder.build_mesh(&block_map, matrix?),
                ))
            })
        }
    });

    let material = materials.add(StandardMaterial {
        base_color: Color::Srgba(Srgba::rgb(0.8, 0.8, 0.8)),
        perceptual_roughness: 0.0,
        ior: 0.0,
        reflectance: 0.0,
        ..Default::default()
    });

    for (i, (entity, _)) in chunk_q.iter().enumerate() {
        let Some(mesh) = results[i].take() else {
            continue;
        };

        commands.entity(entity).insert((
            Name::new("chunk RENDERED"),
            Mesh3d(meshes.add(mesh)),
            MeshMaterial3d(material.clone()),
        ));
    }
}
