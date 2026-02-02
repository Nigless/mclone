use std::collections::HashMap;

use bevy::{
    app::{App, FixedFirst, Plugin},
    ecs::{
        entity::Entity,
        query::{With, Without},
        reflect::ReflectResource,
        resource::Resource,
        system::{Commands, Query, Res, ResMut},
    },
    reflect::Reflect,
    tasks::{AsyncComputeTaskPool, futures_lite::future},
    utils::default,
};
use noise::{NoiseFn, Perlin};

use crate::{
    chunk::{
        AirBlock, BlockId, BlockMap, CHUNK_HEIGHT, Chunk, ChunkData, ChunkGenerationPending,
        ChunkGenerationReady, StoneBlock,
    },
    main_camera::MainCamera,
    transform::Translation,
    utils::{big_fixed::BigFixed, vector_3::Vector3},
};

#[derive(Resource, Reflect, Clone, Debug)]
#[reflect(Resource)]
pub struct Generator {
    #[reflect(ignore)]
    noise: Perlin,
    pub chunks: HashMap<Vector3<i128>, Entity>,
    pub priority: Vec<Vec<Entity>>,
    pub priority_step: u32,
}

impl Generator {
    #[tracing::instrument(skip_all)]
    fn clear_priority(&mut self) {
        self.priority = vec![default(); 100];
    }

    #[tracing::instrument(skip_all)]
    pub fn generate(
        &self,
        chunk_x: i128,
        chunk_y: i128,
        chunk_z: i128,
        map: &BlockMap,
    ) -> ChunkData {
        let chunk = ChunkData::filled(|x, y, z| {
            let x = chunk_x * CHUNK_HEIGHT as i128 + x as i128 - (CHUNK_HEIGHT as i128 / 2);
            let y = chunk_y * CHUNK_HEIGHT as i128 + y as i128 - (CHUNK_HEIGHT as i128 / 2);
            let z = chunk_z * CHUNK_HEIGHT as i128 + z as i128 - (CHUNK_HEIGHT as i128 / 2);

            let scale = 0.02;

            let n = self
                .noise
                .get([x as f64 * scale, y as f64 * scale, z as f64 * scale]);

            if y as f64 > n * 20.0 {
                return map.get_id::<AirBlock>().unwrap();
            };

            return map.get_id::<StoneBlock>().unwrap();
        });

        chunk
    }

    fn sphere(x: i128, y: i128, z: i128, map: &BlockMap) -> BlockId {
        let radius = 50;

        if x * x + y * y + z * z <= radius * radius {
            return map.get_id::<StoneBlock>().unwrap();
        } else {
            return map.get_id::<AirBlock>().unwrap();
        }
    }

    fn cube(x: i128, y: i128, z: i128, map: &BlockMap) -> BlockId {
        let size = 2;

        if x.abs() <= size && y.abs() <= size && z.abs() <= size {
            return map.get_id::<StoneBlock>().unwrap();
        } else {
            return map.get_id::<AirBlock>().unwrap();
        }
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
            priority: vec![default(); 100],
            priority_step: 2,
        }
    }
}

pub struct GeneratorPlugin;

impl Plugin for GeneratorPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Generator::default())
            .register_type::<Generator>()
            .add_systems(
                FixedFirst,
                (
                    spawn_chunks,
                    update_chunk_priority,
                    start_generating,
                    complete_generating,
                ),
            );
    }
}

fn spawn_chunks(
    mut commands: Commands,
    main_camera: Res<MainCamera>,
    mut generator: ResMut<Generator>,

    camera_q: Query<&Translation>,
) {
    let camera_translation = camera_q.get(main_camera.get()).unwrap();

    let chunk_height = CHUNK_HEIGHT as i128;

    let camera_pos = Vector3 {
        x: i128::from(camera_translation.value.x.clone()) / chunk_height,
        y: i128::from(camera_translation.value.y.clone()) / chunk_height,
        z: i128::from(camera_translation.value.z.clone()) / chunk_height,
    };

    for x in -10..=10 {
        for y in -10..=10 {
            for z in -10..=10 {
                let chunk_pos = camera_pos + Vector3 { x, y, z };

                if generator.chunks.contains_key(&chunk_pos) {
                    continue;
                }

                let entity = commands
                    .spawn((
                        Chunk { pos: chunk_pos },
                        Translation {
                            value: Vector3 {
                                x: BigFixed::from(chunk_pos.x * chunk_height),
                                y: BigFixed::from(chunk_pos.y * chunk_height),
                                z: BigFixed::from(chunk_pos.z * chunk_height),
                            },
                        },
                    ))
                    .id();

                generator.chunks.insert(chunk_pos, entity);
            }
        }
    }
}

fn update_chunk_priority(
    mut commands: Commands,
    main_camera: Res<MainCamera>,
    mut generator: ResMut<Generator>,
    camera_q: Query<&Translation>,
    chunk_q: Query<(Entity, &Chunk)>,
) {
    let camera_translation = camera_q.get(main_camera.get()).unwrap();

    let chunk_height = CHUNK_HEIGHT as i128;

    let camera_pos = Vector3 {
        x: i128::from(camera_translation.value.x.clone()) / chunk_height,
        y: i128::from(camera_translation.value.y.clone()) / chunk_height,
        z: i128::from(camera_translation.value.z.clone()) / chunk_height,
    };

    generator.clear_priority();

    for (entity, chunk) in chunk_q {
        let pos = chunk.pos - camera_pos;

        let x = pos.x.abs() / generator.priority_step as i128;
        let y = pos.y.abs() / generator.priority_step as i128;
        let z = pos.z.abs() / generator.priority_step as i128;

        let mut priority = 0;

        if x > priority {
            priority = x;
        }

        if y > priority {
            priority = y;
        }

        if z > priority {
            priority = z;
        };

        if priority >= generator.priority.len() as i128 {
            commands.entity(entity).despawn_children().try_despawn();
            generator.chunks.remove(&chunk.pos);
            continue;
        }

        generator.priority[priority as usize].push(entity);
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
    pending_chunks_q: Query<(), With<ChunkGenerationPending>>,
) {
    let mut task_count = pending_chunks_q.count();

    let pool = AsyncComputeTaskPool::get();

    for (entity, chunk) in generator
        .priority
        .iter()
        .flatten()
        .filter_map(|e| chunk_q.get(*e).ok())
    {
        if task_count >= 20 {
            return;
        }

        let x = chunk.pos.x;
        let y = chunk.pos.y;
        let z = chunk.pos.z;

        let task = {
            let block_map = block_map.clone();
            let generator = generator.clone();

            pool.spawn(async move { generator.generate(x, y, z, &block_map) })
        };

        commands
            .entity(entity)
            .try_insert(ChunkGenerationPending(task));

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
            .try_remove::<ChunkGenerationPending>()
            .try_insert(ChunkGenerationReady::new(data));
    }
}
