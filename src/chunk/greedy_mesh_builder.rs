use core::slice;

use bevy::{platform::collections::HashMap, utils::default};

use crate::chunk::{
    BlockMap, TextureId,
    block_map::BlockId,
    chunk_data::CHUNK_HEIGHT,
    mesh_builder::{ChunkMatrix, Direction, Face, MeshBuilder, VoxelMesh},
};

#[derive(Debug)]
pub struct GreedyMeshBuilder;

impl MeshBuilder for GreedyMeshBuilder {
    fn build_mesh<'a>(&mut self, block_map: &BlockMap, matrix: ChunkMatrix<'a>) -> VoxelMesh {
        let mut mesh = VoxelMesh::new();

        if matrix.is_filled() {
            return mesh;
        };

        let mut solid_voxels = [[[None; CHUNK_HEIGHT + 2]; CHUNK_HEIGHT + 2]; CHUNK_HEIGHT + 2];

        for x in 0..CHUNK_HEIGHT + 2 {
            for y in 0..CHUNK_HEIGHT + 2 {
                for z in 0..CHUNK_HEIGHT + 2 {
                    let Some(id) = matrix.get_block(x as i8 - 1, y as i8 - 1, z as i8 - 1) else {
                        continue;
                    };

                    if block_map.get_properties_by_id(id).unwrap().is_solid {
                        solid_voxels[x][y][z] = Some(id);
                    }
                }
            }
        }

        let get_voxel = |axis: Direction, x: usize, y: usize, z: usize| match axis {
            Direction::X => solid_voxels[x][z][y],
            Direction::Y => solid_voxels[z][x][y],
            Direction::Z => solid_voxels[y][z][x],
            _ => panic!(),
        };

        for axis in [Direction::X, Direction::Y, Direction::Z] {
            for slice_i in 1..CHUNK_HEIGHT + 1 {
                let mut masks_map =
                    HashMap::<BlockId, ([u32; CHUNK_HEIGHT], [u32; CHUNK_HEIGHT])>::new();

                for col_i in 1..CHUNK_HEIGHT + 1 {
                    for block_i in 1..CHUNK_HEIGHT + 1 {
                        let top_voxel = get_voxel(axis, slice_i + 1, col_i, block_i);
                        let current_voxel = get_voxel(axis, slice_i, col_i, block_i);
                        let bottom_voxel = get_voxel(axis, slice_i - 1, col_i, block_i);

                        let Some(id) = current_voxel else {
                            continue;
                        };

                        let (mut up_mask, mut down_mask) =
                            masks_map.get(&id).cloned().unwrap_or_default();

                        if top_voxel.is_none() {
                            up_mask[col_i - 1] |= 1u32 << (block_i - 1);
                        }

                        if bottom_voxel.is_none() {
                            down_mask[col_i - 1] |= 1u32 << (block_i - 1);
                        }

                        masks_map.insert(id, (up_mask, down_mask));
                    }
                }

                for (id, (mut up_mask, mut down_mask)) in masks_map {
                    let texture = block_map.get_properties_by_id(id).unwrap().texture.unwrap();

                    let up_faces = build_faces(&mut up_mask, (slice_i - 1) as u8, texture);
                    let down_faces = build_faces(&mut down_mask, (slice_i - 1) as u8, texture);

                    match axis {
                        Direction::X => {
                            mesh.x.extend(up_faces);
                            mesh.neg_x.extend(down_faces);
                        }
                        Direction::Y => {
                            mesh.y.extend(up_faces);
                            mesh.neg_y.extend(down_faces);
                        }
                        Direction::Z => {
                            mesh.z.extend(up_faces);
                            mesh.neg_z.extend(down_faces);
                        }
                        _ => panic!(),
                    }
                }
            }
        }

        mesh
    }
}

fn expand_right(mask: &mut [u32; CHUNK_HEIGHT], row: u32, col: u32, height: u32) -> u32 {
    let mut width = 0;

    loop {
        let index = (col + width + 1) as usize;

        if index > 31 {
            break;
        }

        if (mask[index] >> row).trailing_ones() < height {
            break;
        }

        mask[index] = (mask[index].rotate_right(height + row) << height.min(31)).rotate_left(row);

        width += 1;
    }

    width
}

fn expand_up(mask: &mut [u32; CHUNK_HEIGHT], row: u32, col: u32) -> u32 {
    let height = (mask[col as usize] >> row).trailing_ones();

    mask[col as usize] =
        (mask[col as usize].rotate_right(height + row) << height.min(31)).rotate_left(row);

    height
}

fn skip_up(mask: &mut [u32; CHUNK_HEIGHT], row: u32, col: u32) -> u32 {
    (mask[col as usize] >> row).trailing_zeros()
}

#[tracing::instrument(skip_all)]
fn build_faces(mask: &mut [u32; CHUNK_HEIGHT], shift: u8, texture: TextureId) -> Vec<Face> {
    let mut faces = Vec::new();

    for col in 0..mask.len() as u32 {
        if mask[col as usize] == 0 {
            continue;
        }

        let mut row = 0;

        loop {
            if row >= 32 {
                break;
            }

            row += skip_up(mask, row, col);

            if row >= 32 {
                break;
            }

            let height = expand_up(mask, row, col);

            let width = expand_right(mask, row, col, height);

            faces.push(
                Face::texture(texture)
                    .start(col as u8, row as u8)
                    .end((col + width) as u8, (row + height - 1) as u8)
                    .shift(shift),
            );

            row += height;
        }
    }

    faces
}
