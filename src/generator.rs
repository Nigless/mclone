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
    utils::default,
};
use noise::{NoiseFn, Perlin};

use crate::{
    chunk::{AirBlock, BlockMap, CHUNK_HEIGHT, Chunk, StoneBlock},
    transform::{BigVec3, Translation},
};

#[derive(Resource, Reflect)]
#[reflect(Resource)]
pub struct Generator {
    #[reflect(ignore)]
    noise: Perlin,
    pub chunks: HashMap<(i16, i16, i16), Entity>,
}

impl Generator {
    pub fn generate(&self, x: i16, y: i16, z: i16, map: &BlockMap) -> Chunk {
        let chunk = Chunk::new(x, y, z).filled(|x, y, z| {
            let scale = 0.05;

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
        self.chunks.get(&(x, y, z)).cloned()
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
    for x in -3..=3 {
        for y in -3..=3 {
            for z in -3..=3 {
                let entity = commands
                    .spawn((
                        generator.generate(x, y, z, &block_map),
                        Translation {
                            value: BigVec3::from(Vec3::new(
                                x as f32 * CHUNK_HEIGHT as f32,
                                y as f32 * CHUNK_HEIGHT as f32,
                                z as f32 * CHUNK_HEIGHT as f32,
                            )),
                        },
                    ))
                    .id();

                generator.chunks.insert((x, y, z), entity);
            }
        }
    }
}
