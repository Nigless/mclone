use bevy::{
    asset::RenderAssetUsages,
    ecs::schedule::Chain,
    math::{Vec2, Vec3},
    mesh::{Indices, Mesh, PrimitiveTopology},
    utils::default,
};

use crate::chunk::{self, AirBlock, BlockId, BlockMap, BlockProperties, CHUNK_HEIGHT, Chunk};

#[derive(Debug, Clone)]
pub struct ChunkMatrix<'a> {
    pub target: &'a Chunk,
    pub x: &'a Chunk,
    pub neg_x: &'a Chunk,
    pub y: &'a Chunk,
    pub neg_y: &'a Chunk,
    pub z: &'a Chunk,
    pub neg_z: &'a Chunk,
}

impl<'a> ChunkMatrix<'a> {
    fn get_block(&self, x: i16, y: i16, z: i16) -> BlockId {
        let last_block = CHUNK_HEIGHT as u16 - 1;

        if x < 0 {
            return self.neg_x.get_block(last_block, y as u16, z as u16);
        }

        if y < 0 {
            return self.neg_y.get_block(x as u16, last_block, z as u16);
        }

        if z < 0 {
            return self.neg_z.get_block(x as u16, y as u16, last_block);
        }

        if x >= CHUNK_HEIGHT as i16 {
            return self.x.get_block(0, y as u16, z as u16);
        }

        if y >= CHUNK_HEIGHT as i16 {
            return self.y.get_block(x as u16, 0, z as u16);
        }

        if z >= CHUNK_HEIGHT as i16 {
            return self.z.get_block(x as u16, y as u16, 0);
        }

        self.target.get_block(x as u16, y as u16, z as u16)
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
    shift: u16,
    start: (u16, u16),
    end: (u16, u16),
}

impl Face {
    pub fn from_x() -> Self {
        Self {
            direction: Direction::X,
            shift: 0,
            start: (0, 0),
            end: (0, 0),
        }
    }

    pub fn from_neg_x() -> Self {
        Self {
            direction: Direction::NegX,
            shift: 0,
            start: (0, 0),
            end: (0, 0),
        }
    }

    pub fn from_y() -> Self {
        Self {
            direction: Direction::Y,
            shift: 0,
            start: (0, 0),
            end: (0, 0),
        }
    }

    pub fn from_neg_y() -> Self {
        Self {
            direction: Direction::NegY,
            shift: 0,
            start: (0, 0),
            end: (0, 0),
        }
    }

    pub fn from_z() -> Self {
        Self {
            direction: Direction::Z,
            shift: 0,
            start: (0, 0),
            end: (0, 0),
        }
    }

    pub fn from_neg_z() -> Self {
        Self {
            direction: Direction::NegZ,
            shift: 0,
            start: (0, 0),
            end: (0, 0),
        }
    }

    pub fn quad(mut self, a: u16, b: u16) -> Self {
        self.start = (a, b);
        self.end = (a, b);

        self
    }

    pub fn start(mut self, a: u16, b: u16) -> Self {
        self.start = (a, b);

        self
    }

    pub fn end(mut self, a: u16, b: u16) -> Self {
        self.end = (a, b);

        self
    }

    pub fn shift(mut self, shift: u16) -> Self {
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
        let (start_a, start_b) = (self.start.0 as f32 - 0.5, self.start.1 as f32 - 0.5);
        let (end_a, end_b) = (self.end.0 as f32 + 0.5, self.end.1 as f32 + 0.5);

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

#[derive(Debug)]
pub struct VoxelMesh {
    x: Vec<Face>,
    neg_x: Vec<Face>,
    y: Vec<Face>,
    neg_y: Vec<Face>,
    z: Vec<Face>,
    neg_z: Vec<Face>,
}

impl VoxelMesh {
    fn new() -> Self {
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

    fn push(&mut self, face: Face) {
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
        let mut indices: Vec<u32> = Vec::with_capacity(faces.len() * 6);

        for face in &faces {
            let base = positions.len() as u32;
            let quad = face.positions();

            positions.extend_from_slice(&quad);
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
        mesh.insert_indices(Indices::U32(indices));

        mesh
    }
}

pub trait MeshBuilder<'a> {
    fn build_mesh(&mut self, chunk: &ChunkMatrix<'a>) -> VoxelMesh;
}

pub struct SimpleMeshBuilder<'a> {
    pub block_map: &'a BlockMap,
}

impl<'a> MeshBuilder<'a> for SimpleMeshBuilder<'a> {
    fn build_mesh(&mut self, matrix: &ChunkMatrix) -> VoxelMesh {
        let mut mesh = VoxelMesh::new();

        let get_block = |x: i16, y: i16, z: i16| {
            let id = matrix.get_block(x, y, z);

            self.block_map.get_properties_by_id(id).unwrap()
        };

        for x in 0..CHUNK_HEIGHT as i16 {
            for y in 0..CHUNK_HEIGHT as i16 {
                for z in 0..CHUNK_HEIGHT as i16 {
                    if !get_block(x, y, z).is_solid {
                        continue;
                    };

                    if !get_block(x + 1, y, z).is_solid {
                        mesh.push(Face::from_x().shift(x as u16).quad(y as u16, z as u16));
                    }

                    if !get_block(x - 1, y, z).is_solid {
                        mesh.push(Face::from_neg_x().shift(x as u16).quad(y as u16, z as u16));
                    }

                    if !get_block(x, y + 1, z).is_solid {
                        mesh.push(Face::from_y().shift(y as u16).quad(x as u16, z as u16));
                    }

                    if !get_block(x, y - 1, z).is_solid {
                        mesh.push(Face::from_neg_y().shift(y as u16).quad(x as u16, z as u16));
                    }

                    if !get_block(x, y, z + 1).is_solid {
                        mesh.push(Face::from_z().shift(z as u16).quad(x as u16, y as u16));
                    }

                    if !get_block(x, y, z - 1).is_solid {
                        mesh.push(Face::from_neg_z().shift(z as u16).quad(x as u16, y as u16));
                    }
                }
            }
        }

        mesh
    }
}

struct Mask {
    target: [bool; CHUNK_HEIGHT * CHUNK_HEIGHT],
    upper: [bool; CHUNK_HEIGHT * CHUNK_HEIGHT],
}

pub struct GreedyMeshBuilder<'a> {
    pub block_map: &'a BlockMap,
    pub matrix: ChunkMatrix<'a>,
}

impl<'a> GreedyMeshBuilder<'a> {
    fn expand_forward(mask: &mut Mask, vertical: u16, horizontal: u16, width: u16) -> u16 {
        let mut len = 0;

        for vertical in vertical..CHUNK_HEIGHT as u16 {
            let mut has_target = false;

            for horizontal in horizontal..(horizontal + width + 1) as u16 {
                let index = (vertical + horizontal * CHUNK_HEIGHT as u16) as usize;

                if mask.target[index] == false && mask.upper[index] == false {
                    return len;
                }

                if mask.target[index] == true && mask.upper[index] == false {
                    has_target = true;
                }
            }

            if !has_target {
                return len;
            }

            for horizontal in horizontal..(horizontal + width + 1) as u16 {
                let index = (vertical + horizontal * CHUNK_HEIGHT as u16) as usize;
                mask.target[index] = false;
                mask.upper[index] = false;
            }

            len += 1;
        }

        return len;
    }

    fn expand_right(mask: &mut Mask, vertical: u16, horizontal: u16, len: u16) -> u16 {
        let mut width = 0;

        for horizontal in horizontal..CHUNK_HEIGHT as u16 {
            let mut has_target = false;

            for vertical in vertical..(vertical + len + 1) {
                let index = (vertical + horizontal * CHUNK_HEIGHT as u16) as usize;

                if mask.target[index] == false && mask.upper[index] == false {
                    return width;
                }

                if mask.target[index] == true && mask.upper[index] == false {
                    has_target = true;
                }
            }

            if !has_target {
                return width;
            }

            for vertical in vertical..(vertical + len + 1) as u16 {
                let index = (vertical + horizontal * CHUNK_HEIGHT as u16) as usize;
                mask.target[index] = false;
                mask.upper[index] = false;
            }

            width += 1;
        }

        return width;
    }

    fn expand_backward(mask: &mut Mask, vertical: u16, horizontal: u16, width: u16) -> u16 {
        let mut len = 0;

        for vertical in vertical..0 {
            let mut has_target = false;

            for horizontal in horizontal..(horizontal + width + 1) as u16 {
                let index = (vertical + horizontal * CHUNK_HEIGHT as u16) as usize;

                if mask.target[index] == false && mask.upper[index] == false {
                    return len;
                }

                if mask.target[index] == true && mask.upper[index] == false {
                    has_target = true;
                }
            }

            if !has_target {
                return len;
            }

            for horizontal in horizontal..(horizontal + width + 1) as u16 {
                let index = (vertical + horizontal * CHUNK_HEIGHT as u16) as usize;
                mask.target[index] = false;
                mask.upper[index] = false;
            }

            len += 1;
        }

        return len;
    }

    fn expand_left(mask: &mut Mask, vertical: u16, horizontal: u16, len: u16) -> u16 {
        let mut width = 0;

        for horizontal in horizontal..0 as u16 {
            let mut has_target = false;

            for vertical in vertical..(vertical + len + 1) {
                let index = (vertical + horizontal * CHUNK_HEIGHT as u16) as usize;

                if mask.target[index] == false && mask.upper[index] == false {
                    return width;
                }

                if mask.target[index] == true && mask.upper[index] == false {
                    has_target = true;
                }
            }

            if !has_target {
                return width;
            }

            for vertical in vertical..(vertical + len + 1) as u16 {
                let index = (vertical + horizontal * CHUNK_HEIGHT as u16) as usize;
                mask.target[index] = false;
                mask.upper[index] = false;
            }

            width += 1;
        }

        return width;
    }

    fn is_solid(&self, id: BlockId) -> bool {
        let Some(props) = self.block_map.get_properties_by_id(id) else {
            return false;
        };

        props.is_solid
    }

    fn mask_x(&self, mut shift: u16) -> Mask {
        let mut chunk = self.matrix.target;

        let target_slice = chunk.slice_x(shift).map(|id| self.is_solid(id));

        shift += 1;

        if shift >= CHUNK_HEIGHT as u16 {
            shift = 0;
            chunk = self.matrix.x;
        }

        let upper_slice = chunk.slice_x(shift).map(|id| self.is_solid(id));

        return Mask {
            upper: upper_slice,
            target: target_slice,
        };
    }

    fn mask_neg_x(&self, mut shift: u16) -> Mask {
        let mut chunk = self.matrix.target;

        let target_slice = chunk.slice_x(shift).map(|id| self.is_solid(id));

        shift = shift.saturating_sub(1);

        if shift == 0 {
            shift = (CHUNK_HEIGHT - 1) as u16;
            chunk = self.matrix.neg_x;
        }

        let upper_slice = chunk.slice_x(shift).map(|id| self.is_solid(id));

        return Mask {
            upper: upper_slice,
            target: target_slice,
        };
    }

    fn mask_y(&self, mut shift: u16) -> Mask {
        let mut chunk = self.matrix.target;

        let target_slice = chunk.slice_y(shift).map(|id| self.is_solid(id));

        shift += 1;

        if shift >= CHUNK_HEIGHT as u16 {
            shift = 0;
            chunk = self.matrix.y;
        }

        let upper_slice = chunk.slice_y(shift).map(|id| self.is_solid(id));

        return Mask {
            upper: upper_slice,
            target: target_slice,
        };
    }

    fn mask_neg_y(&self, mut shift: u16) -> Mask {
        let mut chunk = self.matrix.target;

        let target_slice = chunk.slice_y(shift).map(|id| self.is_solid(id));

        shift = shift.saturating_sub(1);

        if shift == 0 {
            shift = (CHUNK_HEIGHT - 1) as u16;
            chunk = self.matrix.neg_y;
        }

        let upper_slice = chunk.slice_y(shift).map(|id| self.is_solid(id));

        return Mask {
            upper: upper_slice,
            target: target_slice,
        };
    }

    fn mask_z(&self, mut shift: u16) -> Mask {
        let mut chunk = self.matrix.target;

        let target_slice = chunk.slice_z(shift).map(|id| self.is_solid(id));

        shift += 1;

        if shift >= CHUNK_HEIGHT as u16 {
            shift = 0;
            chunk = self.matrix.z;
        }

        let upper_slice = chunk.slice_z(shift).map(|id| self.is_solid(id));

        return Mask {
            upper: upper_slice,
            target: target_slice,
        };
    }

    fn mask_neg_z(&self, mut shift: u16) -> Mask {
        let mut chunk = self.matrix.target;

        let target_slice = chunk.slice_z(shift).map(|id| self.is_solid(id));

        shift = shift.saturating_sub(1);

        if shift == 0 {
            shift = (CHUNK_HEIGHT - 1) as u16;
            chunk = self.matrix.neg_z;
        }

        let upper_slice = chunk.slice_z(shift).map(|id| self.is_solid(id));

        return Mask {
            upper: upper_slice,
            target: target_slice,
        };
    }
}

impl<'a> MeshBuilder<'a> for GreedyMeshBuilder<'a> {
    fn build_mesh(&mut self, matrix: &ChunkMatrix<'a>) -> VoxelMesh {
        let mut mesh = VoxelMesh::new();

        for direction in [
            Direction::X,
            Direction::NegX,
            Direction::Y,
            Direction::NegY,
            Direction::Z,
            Direction::NegZ,
        ] {
            for shift in 0..CHUNK_HEIGHT as u16 {
                let mut mask = match direction {
                    Direction::X => self.mask_x(shift),
                    Direction::NegX => self.mask_neg_x(shift),
                    Direction::Y => self.mask_y(shift),
                    Direction::NegY => self.mask_neg_y(shift),
                    Direction::Z => self.mask_z(shift),
                    Direction::NegZ => self.mask_neg_z(shift),
                };

                for horizontal in 0..CHUNK_HEIGHT as u16 {
                    for vertical in 0..CHUNK_HEIGHT as u16 {
                        let index = (vertical + horizontal * CHUNK_HEIGHT as u16) as usize;

                        if mask.target[index] == false || mask.upper[index] == true {
                            continue;
                        }

                        let mut start_v = vertical;
                        let mut start_h = horizontal;

                        let mut end_v = vertical;
                        let mut end_h = horizontal;

                        if end_v < (CHUNK_HEIGHT - 1) as u16 {
                            end_v += Self::expand_forward(
                                &mut mask,
                                end_v + 1,
                                start_h,
                                end_h - start_h,
                            );
                        }

                        if end_h < (CHUNK_HEIGHT - 1) as u16 {
                            end_h +=
                                Self::expand_right(&mut mask, start_v, end_h + 1, end_v - start_v);
                        }

                        if start_v > 0 {
                            start_v -= Self::expand_backward(
                                &mut mask,
                                start_v - 1,
                                start_h,
                                end_h - start_h,
                            );
                        }

                        if start_h > 0 {
                            start_h -=
                                Self::expand_left(&mut mask, start_v, start_h - 1, end_v - start_v);
                        }

                        let face = match direction {
                            Direction::X => Face::from_x(),
                            Direction::NegX => Face::from_neg_x(),
                            Direction::Y => Face::from_y(),
                            Direction::NegY => Face::from_neg_y(),
                            Direction::Z => Face::from_z(),
                            Direction::NegZ => Face::from_neg_z(),
                        };

                        mesh.push(face.start(start_v, start_h).end(end_v, end_h).shift(shift));
                    }
                }
            }
        }

        mesh
    }
}
