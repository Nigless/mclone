use std::collections::HashMap;

use bevy::{
    app::{App, Plugin, Startup},
    ecs::{
        entity::Entity,
        reflect::ReflectResource,
        resource::Resource,
        system::{Commands, Res, ResMut},
    },
    math::Vec3,
    reflect::Reflect,
    tasks::TaskPool,
    utils::default,
};
use noise::{NoiseFn, Perlin};

use crate::{
    chunk::{AirBlock, BlockMap, CHUNK_HEIGHT, Chunk, StoneBlock},
    lib::{big_fixed::BigFixed, vector_3::Vector3},
    transform::Translation,
};

#[derive(Resource, Reflect)]
#[reflect(Resource)]
pub struct Generator {
    #[reflect(ignore)]
    noise: Perlin,
    pub chunks: HashMap<Vector3<i16>, Entity>,
}

impl Generator {
    pub fn generate(&self, x: i16, y: i16, z: i16, map: &BlockMap) -> Chunk {
        let chunk = Chunk::new(x, y, z).filled(|x, y, z| {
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

    pub fn get_chunk(&self, x: i16, y: i16, z: i16) -> Option<Entity> {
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
            .add_systems(Startup, generate);
    }
}

fn generate(mut commands: Commands, mut generator: ResMut<Generator>, block_map: Res<BlockMap>) {
    // let pool = TaskPool::new();
    // let mut results = pool.scope(|s| {
    //     for x in -20..=20 {
    //         for y in -20..=20 {
    //             for z in -20..=20 {
    //                 s.spawn(async { (&generator).generate(x, y, z, &block_map) });
    //             }
    //         }
    //     }
    // });

    for x in -10..=10 {
        for y in -10..=10 {
            for z in -10..=10 {
                let entity = commands
                    .spawn((
                        generator.generate(x, y, z, &block_map),
                        Translation {
                            value: Vector3::new(
                                (x as i32 * CHUNK_HEIGHT as i32).into(),
                                (y as i32 * CHUNK_HEIGHT as i32).into(),
                                (z as i32 * CHUNK_HEIGHT as i32).into(),
                            ),
                        },
                    ))
                    .id();

                generator.chunks.insert(Vector3 { x, y, z }, entity);
            }
        }
    }
}
