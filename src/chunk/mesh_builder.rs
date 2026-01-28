use bevy::{
    asset::RenderAssetUsages,
    ecs::schedule::Chain,
    math::{Vec2, Vec3},
    mesh::{Indices, Mesh, MeshVertexAttribute, PrimitiveTopology},
    utils::default,
};
use noise::Vector2;

use crate::chunk::{
    self, AirBlock, BlockId, BlockMap, BlockProperties, CHUNK_HEIGHT, Chunk, ChunkData,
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
    pub fn get_block(&self, x: i16, y: i16, z: i16) -> BlockId {
        let last_block = CHUNK_HEIGHT as u8 - 1;

        if x < 0 {
            return self.neg_x.get_block(last_block, y as u8, z as u8);
        }

        if y < 0 {
            return self.neg_y.get_block(x as u8, last_block, z as u8);
        }

        if z < 0 {
            return self.neg_z.get_block(x as u8, y as u8, last_block);
        }

        if x >= CHUNK_HEIGHT as i16 {
            return self.x.get_block(0, y as u8, z as u8);
        }

        if y >= CHUNK_HEIGHT as i16 {
            return self.y.get_block(x as u8, 0, z as u8);
        }

        if z >= CHUNK_HEIGHT as i16 {
            return self.z.get_block(x as u8, y as u8, 0);
        }

        self.target.get_block(x as u8, y as u8, z as u8)
    }
}

#[derive(Debug, Clone)]
#[repr(u8)]
pub enum Direction {
    X,
    NegX,
    Y,
    NegY,
    Z,
    NegZ,
}

#[derive(Debug, Clone)]
pub struct Face {
    direction: Direction,
    start: Vector2<u8>,
    end: Vector2<u8>,
    shift: u8,
    indexes: Vec<u8>,
}

impl Face {
    fn empty() -> Self {
        Self {
            direction: Direction::X,
            shift: default(),
            start: default(),
            end: default(),
            indexes: default(),
        }
    }

    pub fn from_x() -> Self {
        Self {
            direction: Direction::X,
            ..Self::empty()
        }
    }

    pub fn from_neg_x() -> Self {
        Self {
            direction: Direction::NegX,
            ..Self::empty()
        }
    }

    pub fn from_y() -> Self {
        Self {
            direction: Direction::Y,
            ..Self::empty()
        }
    }

    pub fn from_neg_y() -> Self {
        Self {
            direction: Direction::NegY,
            ..Self::empty()
        }
    }

    pub fn from_z() -> Self {
        Self {
            direction: Direction::Z,
            ..Self::empty()
        }
    }

    pub fn from_neg_z() -> Self {
        Self {
            direction: Direction::NegZ,
            ..Self::empty()
        }
    }

    pub fn quad(mut self, a: u8, b: u8) -> Self {
        self.start = Vector2::new(a, b);
        self.end = Vector2::new(a, b);

        self
    }

    pub fn indexes(mut self, indexes: &[u8]) -> Self {
        self.indexes.extend(indexes);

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

    pub fn normals(&self) -> [Vec3; 4] {
        let normal = match self.direction {
            Direction::X => Vec3::X,
            Direction::NegX => Vec3::NEG_X,
            Direction::Y => Vec3::Y,
            Direction::NegY => Vec3::NEG_Y,
            Direction::Z => Vec3::Z,
            Direction::NegZ => Vec3::NEG_Z,
        };

        [normal, normal, normal, normal]
    }

    pub fn uvs(&self) -> [Vec2; 4] {
        [
            Vec2::new(0.0, 0.0),
            Vec2::new(1.0, 0.0),
            Vec2::new(1.0, 1.0),
            Vec2::new(0.0, 1.0),
        ]
    }

    pub fn indices(&self) -> [u32; 6] {
        [0, 1, 2, 1, 2, 3]
    }

    pub fn positions(&self) -> [Vec3; 4] {
        let shift = self.shift as f32;
        let (start_a, start_b) = (self.start.x as f32 - 0.5, self.start.y as f32 - 0.5);
        let (end_a, end_b) = (self.end.x as f32 + 0.5, self.end.y as f32 + 0.5);

        match self.direction {
            Direction::X => [
                Vec3::new(shift + 0.5, start_a, start_b),
                Vec3::new(shift + 0.5, end_a, start_b),
                Vec3::new(shift + 0.5, end_a, end_b),
                Vec3::new(shift + 0.5, start_a, end_b),
            ],
            Direction::NegX => [
                Vec3::new(shift - 0.5, start_a, start_b),
                Vec3::new(shift - 0.5, start_a, end_b),
                Vec3::new(shift - 0.5, end_a, end_b),
                Vec3::new(shift - 0.5, end_a, start_b),
            ],
            Direction::Y => [
                Vec3::new(start_a, shift + 0.5, start_b),
                Vec3::new(start_a, shift + 0.5, end_b),
                Vec3::new(end_a, shift + 0.5, end_b),
                Vec3::new(end_a, shift + 0.5, start_b),
            ],
            Direction::NegY => [
                Vec3::new(start_a, shift - 0.5, start_b),
                Vec3::new(end_a, shift - 0.5, start_b),
                Vec3::new(end_a, shift - 0.5, end_b),
                Vec3::new(start_a, shift - 0.5, end_b),
            ],
            Direction::Z => [
                Vec3::new(start_a, start_b, shift + 0.5),
                Vec3::new(end_a, start_b, shift + 0.5),
                Vec3::new(end_a, end_b, shift + 0.5),
                Vec3::new(start_a, end_b, shift + 0.5),
            ],
            Direction::NegZ => [
                Vec3::new(start_a, start_b, shift - 0.5),
                Vec3::new(start_a, end_b, shift - 0.5),
                Vec3::new(end_a, end_b, shift - 0.5),
                Vec3::new(end_a, start_b, shift - 0.5),
            ],
        }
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

    fn faces(&self) -> Vec<Face> {
        let mut result = Vec::new();
        result.extend(self.x.clone());
        result.extend(self.neg_x.clone());
        result.extend(self.y.clone());
        result.extend(self.neg_y.clone());
        result.extend(self.z.clone());
        result.extend(self.neg_z.clone());

        return result;
    }

    pub fn push(&mut self, face: Face) {
        match face.direction {
            Direction::X => self.x.push(face),
            Direction::NegX => self.neg_x.push(face),
            Direction::Y => self.y.push(face),
            Direction::NegY => self.neg_y.push(face),
            Direction::Z => self.z.push(face),
            Direction::NegZ => self.neg_z.push(face),
        }
    }
}

impl From<VoxelMesh> for Mesh {
    fn from(value: VoxelMesh) -> Self {
        let faces = value.faces();

        let mut positions: Vec<Vec3> = Vec::with_capacity(faces.len() * 4);
        let mut normals: Vec<Vec3> = Vec::with_capacity(faces.len() * 4);
        let mut indices: Vec<u32> = Vec::with_capacity(faces.len() * 6);

        for face in &faces {
            let base = positions.len() as u32;

            positions.extend_from_slice(&face.positions());
            normals.extend_from_slice(&face.normals());
            indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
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
        mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
        mesh.insert_indices(Indices::U32(indices));

        mesh
    }
}

pub trait MeshBuilder {
    fn build_mesh<'a>(&mut self, block_map: &BlockMap, matrix: ChunkMatrix<'a>) -> VoxelMesh;
}
