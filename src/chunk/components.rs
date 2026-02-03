use bevy::{
    camera::visibility::Visibility,
    ecs::{component::Component, entity::Entity, name::Name},
    reflect::Reflect,
    tasks::Task,
};

use crate::{
    chunk::{chunk_data::ChunkData, mesh_builder::VoxelMesh},
    utils::vector_3::Vector3,
};

#[derive(Component, Clone, Reflect, Debug)]
#[require(Name::new("chunk"))]
#[require(Visibility)]
pub struct Chunk {
    pub pos: Vector3<i128>,
}

#[derive(Component)]
pub struct ChunkGenerationPending(pub Task<ChunkData>);

#[derive(Component)]
pub struct ChunkGenerationReady(pub Option<ChunkData>);

impl ChunkGenerationReady {
    pub fn new(data: ChunkData) -> Self {
        Self(Some(data))
    }
}

#[derive(Component)]
pub struct ChunkMeshingPending(pub Task<(VoxelMesh, Vec<(Entity, ChunkData)>)>);

#[derive(Component)]
pub struct ChunkMeshingReady(pub VoxelMesh);
