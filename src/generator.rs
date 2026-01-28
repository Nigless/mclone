use std::{collections::HashMap, sync::Arc};

use bevy::{
    app::{App, FixedFirst, Plugin, Startup},
    ecs::{
        entity::Entity,
        query::Without,
        reflect::ReflectResource,
        resource::Resource,
        system::{Commands, Query, Res, ResMut},
    },
    math::Vec3,
    reflect::Reflect,
    tasks::{AsyncComputeTaskPool, TaskPool, futures_lite::future},
    utils::default,
};
use noise::{NoiseFn, Perlin};

use crate::{
    chunk::{
        AirBlock, BlockMap, CHUNK_HEIGHT, Chunk, ChunkData, ChunkGenerationPending,
        ChunkGenerationReady, StoneBlock,
    },
    lib::{big_fixed::BigFixed, vector_3::Vector3},
    transform::Translation,
};

#[derive(Resource, Reflect, Clone)]
#[reflect(Resource)]
pub struct Generator {
    #[reflect(ignore)]
    noise: Perlin,
    pub chunks: HashMap<Vector3<i128>, Entity>,
}

impl Generator {
    pub fn generate(
        &self,
        chunk_x: i128,
        chunk_y: i128,
        chunk_z: i128,
        map: &BlockMap,
    ) -> ChunkData {
        let chunk = ChunkData::filled(|x, y, z| {
            let x = chunk_x * CHUNK_HEIGHT as i128 + x as i128;
            let y = chunk_y * CHUNK_HEIGHT as i128 + y as i128;
            let z = chunk_z * CHUNK_HEIGHT as i128 + z as i128;

            let scale = 0.02;

            let n = self
                .noise
                .get([x as f64 * scale, y as f64 * scale, z as f64 * scale]);

            if n > 0.1 {
                return map.get_id::<AirBlock>().unwrap();
            };

            return map.get_id::<StoneBlock>().unwrap();
        });

        chunk
    }

    pub fn get_chunk(&self, x: i128, y: i128, z: i128) -> Option<Entity> {
        self.chunks.get(&Vector3 { x, y, z }).cloned()
    }
}

impl Default for Generator {
    fn default() -> Self {
        Self {
            noise: default(),
            chunks: default(),
        }
    }
}

pub struct GeneratorPlugin;

impl Plugin for GeneratorPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Generator::default())
            .register_type::<Generator>()
            .add_systems(Startup, spawn_chunks)
            .add_systems(FixedFirst, (start_generating, complete_generating));
    }
}

fn spawn_chunks(mut commands: Commands, mut generator: ResMut<Generator>) {
    for x in -10..=10 {
        for y in -10..=10 {
            for z in -10..=10 {
                let entity = commands
                    .spawn((
                        Chunk::new(x, y, z),
                        Translation {
                            value: Vector3::new(
                                (x * CHUNK_HEIGHT as i128).into(),
                                (y * CHUNK_HEIGHT as i128).into(),
                                (z * CHUNK_HEIGHT as i128).into(),
                            ),
                        },
                    ))
                    .id();

                generator.chunks.insert(Vector3 { x, y, z }, entity);
            }
        }
    }
}

fn start_generating(
    mut commands: Commands,
    generator: ResMut<Generator>,
    block_map: Res<BlockMap>,
    chunk_q: Query<
        (Entity, &Chunk),
        (
            Without<ChunkGenerationPending>,
            Without<ChunkGenerationReady>,
        ),
    >,
    pending_chunks: Query<&ChunkGenerationPending>,
) {
    let mut task_count = pending_chunks.count();

    let pool = AsyncComputeTaskPool::get();

    for (entity, chunk) in chunk_q {
        if task_count >= 8 {
            return;
        }

        let x = chunk.pos.x;
        let y = chunk.pos.y;
        let z = chunk.pos.z;

        let task = {
            let generator = generator.clone();
            let block_map = block_map.clone();

            pool.spawn(async move { generator.generate(x, y, z, &block_map) })
        };

        commands.entity(entity).insert(ChunkGenerationPending(task));
        task_count += 1;
    }
}

fn complete_generating(
    mut commands: Commands,
    generating_q: Query<(Entity, &mut ChunkGenerationPending)>,
) {
    for (entity, mut generating) in generating_q {
        let Some(data) = future::block_on(future::poll_once(&mut generating.0)) else {
            continue;
        };

        commands
            .entity(entity)
            .remove::<ChunkGenerationPending>()
            .insert(ChunkGenerationReady(data));
    }
}
