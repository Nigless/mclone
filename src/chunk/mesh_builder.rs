use bevy::{
    asset::RenderAssetUsages,
    math::{Vec2, Vec3},
    mesh::{Indices, Mesh, PrimitiveTopology},
    utils::default,
};
use noise::Vector2;

use crate::chunk::{
    BlockMap, TextureId,
    block_map::BlockId,
    chunk_data::{CHUNK_HEIGHT, ChunkData},
    texture_map::ChunkMaterial,
};

#[derive(Debug, Clone)]
pub struct ChunkMatrix<'a> {
    pub target: &'a ChunkData,
    pub x: &'a ChunkData,
    pub neg_x: &'a ChunkData,
    pub y: &'a ChunkData,
    pub neg_y: &'a ChunkData,
    pub z: &'a ChunkData,
    pub neg_z: &'a ChunkData,
}

impl<'a> ChunkMatrix<'a> {
    #[tracing::instrument(skip_all)]
    pub fn is_filled(&self) -> bool {
        let block_id = self.target.get_block(0, 0, 0);

        for chunk in [
            self.target,
            self.x,
            self.neg_x,
            self.y,
            self.neg_y,
            self.z,
            self.neg_z,
        ] {
            if !chunk.is_filled() {
                return false;
            };

            if block_id != chunk.get_block(0, 0, 0) {
                return false;
            }
        }

        true
    }

    pub fn get_block(&self, x: i8, y: i8, z: i8) -> Option<BlockId> {
        let last_block = CHUNK_HEIGHT as u8 - 1;

        if x < 0 {
            return self.neg_x.try_get_block(last_block, y as u8, z as u8);
        }

        if y < 0 {
            return self.neg_y.try_get_block(x as u8, last_block, z as u8);
        }

        if z < 0 {
            return self.neg_z.try_get_block(x as u8, y as u8, last_block);
        }

        if x >= CHUNK_HEIGHT as i8 {
            return self.x.try_get_block(0, y as u8, z as u8);
        }

        if y >= CHUNK_HEIGHT as i8 {
            return self.y.try_get_block(x as u8, 0, z as u8);
        }

        if z >= CHUNK_HEIGHT as i8 {
            return self.z.try_get_block(x as u8, y as u8, 0);
        }

        self.target.try_get_block(x as u8, y as u8, z as u8)
    }
}

#[derive(Debug, Clone, Copy)]
#[repr(u8)]
pub enum Direction {
    PosX,
    NegX,
    PosY,
    NegY,
    PosZ,
    NegZ,
}

impl From<u8> for Direction {
    fn from(value: u8) -> Self {
        [
            Direction::PosX,
            Direction::NegX,
            Direction::PosY,
            Direction::NegY,
            Direction::PosZ,
            Direction::NegZ,
        ][value as usize]
    }
}

#[derive(Debug, Clone)]
pub struct Face {
    pub start: Vector2<u8>,
    pub end: Vector2<u8>,
    pub shift: u8,
    pub texture_id: TextureId,
}

impl Face {
    pub fn texture(texture: TextureId) -> Self {
        Self {
            shift: default(),
            start: default(),
            end: default(),
            texture_id: texture,
        }
    }

    pub fn quad(mut self, a: u8, b: u8) -> Self {
        self.start = Vector2::new(a, b);
        self.end = Vector2::new(a, b);

        self
    }

    pub fn start(mut self, a: u8, b: u8) -> Self {
        self.start = Vector2::new(a, b);

        self
    }

    pub fn end(mut self, a: u8, b: u8) -> Self {
        self.end = Vector2::new(a, b);

        self
    }

    pub fn shift(mut self, shift: u8) -> Self {
        self.shift = shift;

        self
    }

    pub fn uvs(&self) -> [Vec2; 4] {
        let width = (self.end.x - self.start.x + 1) as f32;
        let height = (self.end.y - self.start.y + 1) as f32;

        [
            Vec2::new(width, 0.0),
            Vec2::new(0.0, 0.0),
            Vec2::new(0.0, height),
            Vec2::new(width, height),
        ]
    }

    pub fn indices(&self) -> [u32; 6] {
        [0, 1, 2, 1, 2, 3]
    }
}

#[derive(Debug, Clone)]
pub struct VoxelMesh {
    pub x: Vec<Face>,
    pub neg_x: Vec<Face>,
    pub y: Vec<Face>,
    pub neg_y: Vec<Face>,
    pub z: Vec<Face>,
    pub neg_z: Vec<Face>,
}

impl VoxelMesh {
    pub fn new() -> Self {
        Self {
            x: default(),
            neg_x: default(),
            y: default(),
            neg_y: default(),
            z: default(),
            neg_z: default(),
        }
    }

    fn faces(&self) -> Vec<(Direction, &Vec<Face>)> {
        let mut result = Vec::new();
        result.push((Direction::PosX, &self.x));
        result.push((Direction::NegX, &self.neg_x));
        result.push((Direction::PosY, &self.y));
        result.push((Direction::NegY, &self.neg_y));
        result.push((Direction::PosZ, &self.z));
        result.push((Direction::NegZ, &self.neg_z));

        return result;
    }
}

impl From<VoxelMesh> for Mesh {
    fn from(value: VoxelMesh) -> Self {
        let directions = value.faces();
        let faces_count: usize = directions.iter().map(|(_, faces)| faces.len()).sum();

        let mut positions: Vec<Vec3> = Vec::with_capacity(faces_count * 4);
        let mut uvs: Vec<Vec2> = Vec::with_capacity(faces_count * 4);
        let mut indexes: Vec<u32> = Vec::with_capacity(faces_count * 4);
        let mut indices: Vec<u32> = Vec::with_capacity(faces_count * 6);

        for (direction, faces) in directions {
            for face in faces {
                let base = positions.len() as u32;

                let shift = face.shift as f32;
                let (start_a, start_b) = (face.start.x as f32 - 0.5, face.start.y as f32 - 0.5);
                let (end_a, end_b) = (face.end.x as f32 + 0.5, face.end.y as f32 + 0.5);

                let face_positions = match direction {
                    Direction::PosX => [
                        Vec3::new(shift + 0.5, end_b, start_a),
                        Vec3::new(shift + 0.5, end_b, end_a),
                        Vec3::new(shift + 0.5, start_b, end_a),
                        Vec3::new(shift + 0.5, start_b, start_a),
                    ],
                    Direction::NegX => [
                        Vec3::new(shift - 0.5, end_b, end_a),
                        Vec3::new(shift - 0.5, end_b, start_a),
                        Vec3::new(shift - 0.5, start_b, start_a),
                        Vec3::new(shift - 0.5, start_b, end_a),
                    ],
                    Direction::PosY => [
                        Vec3::new(start_b, shift + 0.5, start_a),
                        Vec3::new(start_b, shift + 0.5, end_a),
                        Vec3::new(end_b, shift + 0.5, end_a),
                        Vec3::new(end_b, shift + 0.5, start_a),
                    ],
                    Direction::NegY => [
                        Vec3::new(end_b, shift - 0.5, start_a),
                        Vec3::new(end_b, shift - 0.5, end_a),
                        Vec3::new(start_b, shift - 0.5, end_a),
                        Vec3::new(start_b, shift - 0.5, start_a),
                    ],
                    Direction::PosZ => [
                        Vec3::new(end_a, end_b, shift + 0.5),
                        Vec3::new(start_a, end_b, shift + 0.5),
                        Vec3::new(start_a, start_b, shift + 0.5),
                        Vec3::new(end_a, start_b, shift + 0.5),
                    ],
                    Direction::NegZ => [
                        Vec3::new(start_a, end_b, shift - 0.5),
                        Vec3::new(end_a, end_b, shift - 0.5),
                        Vec3::new(end_a, start_b, shift - 0.5),
                        Vec3::new(start_a, start_b, shift - 0.5),
                    ],
                };

                positions.extend_from_slice(&face_positions);
                uvs.extend_from_slice(&face.uvs());
                indexes.extend_from_slice(&[face.texture_id.0 as u32; 4]);
                indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
            }
        }

        let mut mesh = Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD | RenderAssetUsages::MAIN_WORLD,
        );

        positions = positions
            .iter()
            .map(|v| v - (CHUNK_HEIGHT / 2) as f32 + 0.5)
            .collect();

        mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
        mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
        mesh.insert_attribute(ChunkMaterial::ATTRIBUTE_TEXTURE_INDEX, indexes);
        mesh.insert_indices(Indices::U32(indices));

        mesh
    }
}

pub trait MeshBuilder {
    fn build_mesh<'a>(&mut self, block_map: &BlockMap, matrix: ChunkMatrix<'a>) -> VoxelMesh;
}
