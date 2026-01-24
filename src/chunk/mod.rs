use std::{
    any::{Any, TypeId},
    collections::HashMap,
    marker::PhantomData,
};

use bevy::{
    app::{App, Plugin, PostStartup, Startup},
    asset::{Asset, Assets, RenderAssetUsages},
    color::{Color, palettes::basic},
    ecs::{
        component::Component,
        entity::Entity,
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
    transform::components::Transform,
    utils::default,
};

pub mod mesh_builder;
use crate::{
    chunk::mesh_builder::{ChunkMatrix, GreedyMeshBuilder, MeshBuilder, SimpleMeshBuilder},
    generator::{self, Generator},
    transform::Translation,
};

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
    pos: (i16, i16, i16),
    blocks: [u16; CHUNK_CAPACITY],
}

impl Chunk {
    pub fn new(x: i16, y: i16, z: i16) -> Self {
        Self {
            pos: (x, y, z),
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
                    let abs_x = x as i16 + self.pos.0 * CHUNK_HEIGHT as i16;
                    let abs_y = y as i16 + self.pos.1 * CHUNK_HEIGHT as i16;
                    let abs_z = z as i16 + self.pos.2 * CHUNK_HEIGHT as i16;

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
        .add_systems(PostStartup, (debug_chunk, generate_mesh))
        .insert_resource(WireframeConfig {
            global: true,
            default_color: Color::Srgba(basic::AQUA),
        });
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

fn generate_mesh(
    mut commands: Commands,
    chunk_q: Query<(Entity, &Chunk)>,
    block_map: Res<BlockMap>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    generator: Res<Generator>,
) {
    for (entity, chunk) in chunk_q {
        let x = chunk.pos.0;
        let y = chunk.pos.1;
        let z = chunk.pos.2;

        let get_chunk = |x: i16, y: i16, z: i16| {
            generator
                .get_chunk(x, y, z)
                .and_then(|entity| chunk_q.get(entity).ok().map(|c| c.1))
        };

        let Some(chunk_x) = get_chunk(x + 1, y, z) else {
            continue;
        };

        let Some(chunk_neg_x) = get_chunk(x - 1, y, z) else {
            continue;
        };

        let Some(chunk_y) = get_chunk(x, y + 1, z) else {
            continue;
        };

        let Some(chunk_neg_y) = get_chunk(x, y - 1, z) else {
            continue;
        };

        let Some(chunk_z) = get_chunk(x, y, z + 1) else {
            continue;
        };

        let Some(chunk_neg_z) = get_chunk(x, y, z - 1) else {
            continue;
        };

        let matrix = ChunkMatrix {
            target: chunk,
            x: chunk_x,
            neg_x: chunk_neg_x,
            y: chunk_y,
            neg_y: chunk_neg_y,
            z: chunk_z,
            neg_z: chunk_neg_z,
        };

        let mesh = GreedyMeshBuilder {
            block_map: &block_map,
            matrix: matrix.clone(),
        }
        .build_mesh(&matrix);

        let material = materials.add(StandardMaterial::from_color(basic::RED));

        commands.entity(entity).insert((
            Name::new("chunk RENDERED"),
            Mesh3d(meshes.add(Mesh::from(mesh))),
            MeshMaterial3d(material),
        ));
    }
}
