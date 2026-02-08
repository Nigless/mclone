use bevy::{
    app::{App, FixedFirst, Plugin},
    asset::Assets,
    ecs::{
        entity::Entity,
        query::Without,
        system::{Commands, Query, Res, ResMut},
    },
    mesh::{Mesh, Mesh3d},
    pbr::MeshMaterial3d,
    reflect::Reflect,
    tasks::{AsyncComputeTaskPool, futures_lite::future},
};

pub mod block_map;
pub mod chunk_data;
pub mod components;
pub mod greedy_mesh_builder;
pub mod mesh_builder;
pub mod texture_map;
use crate::{
    asset_collection::AssetCollection,
    chunk::{
        block_map::{
            Block, BlockMap, BlockMapPlugin, BlockProperties, BlockResolver, RegisterBlock,
            TextureFaces,
        },
        components::{Chunk, ChunkGenerationReady, ChunkMeshingPending, ChunkMeshingReady},
        greedy_mesh_builder::GreedyMeshBuilder,
        mesh_builder::{ChunkMatrix, MeshBuilder},
        texture_map::{ChunkMaterial, ChunkMaterialAsset},
    },
    generator::Generator,
    utils::vector_3::Vector3,
};

pub struct AirBlock;

impl Block for AirBlock {
    fn props(_: BlockResolver) -> BlockProperties {
        BlockProperties {
            is_solid: false,
            texture: TextureFaces::None,
        }
    }
}

pub struct DirtBlock;

impl Block for DirtBlock {
    fn props(mut rsv: BlockResolver) -> BlockProperties {
        BlockProperties {
            is_solid: true,
            texture: TextureFaces::Uniform(rsv.load_texture("dirt.png")),
        }
    }
}

pub struct GrassBlock;

impl Block for GrassBlock {
    fn props(mut rsv: BlockResolver) -> BlockProperties {
        BlockProperties {
            is_solid: true,
            texture: TextureFaces::Sided {
                top: rsv.load_texture("grass_top.png"),
                sides: rsv.load_texture("grass_side.png"),
                bottom: rsv.load_texture("dirt.png"),
            },
        }
    }
}

pub struct StoneBlock;

impl Block for StoneBlock {
    fn props(mut rsv: BlockResolver) -> BlockProperties {
        BlockProperties {
            is_solid: true,
            texture: TextureFaces::Uniform(rsv.load_texture("stone.png")),
        }
    }
}

#[derive(Hash, Eq, PartialEq, Clone, Copy, Debug, Reflect)]
pub struct TextureId(u16);

pub struct ChunkPlugin;

impl Plugin for ChunkPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(BlockMapPlugin)
            .register_block::<AirBlock>()
            .register_block::<StoneBlock>()
            .register_block::<DirtBlock>()
            .register_block::<GrassBlock>()
            .add_systems(
                FixedFirst,
                (start_mesh_generating, complete_mesh_generating),
            );
    }
}

fn start_mesh_generating(
    mut commands: Commands,
    chunk_q: Query<(Entity, &Chunk), (Without<ChunkMeshingReady>, Without<ChunkMeshingPending>)>,
    mut generated_chunk_q: Query<&mut ChunkGenerationReady>,
    generator: Res<Generator>,
    block_map: Res<BlockMap>,
) {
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

            (GreedyMeshBuilder.build_mesh(&block_map, matrix), data)
        });

        commands
            .entity(target)
            .try_insert(ChunkMeshingPending(task));
    }
}

fn complete_mesh_generating(
    mut commands: Commands,
    chunk_q: Query<(Entity, &mut ChunkMeshingPending)>,
    materials: Res<AssetCollection<ChunkMaterial>>,
    mut meshes: ResMut<Assets<Mesh>>,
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
