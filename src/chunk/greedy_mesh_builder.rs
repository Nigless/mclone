use bevy::platform::collections::HashMap;

use crate::chunk::{
    BlockMap, TextureId,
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
            Direction::PosX => solid_voxels[x][z][y],
            Direction::PosY => solid_voxels[z][x][y],
            Direction::PosZ => solid_voxels[y][z][x],
            _ => panic!(),
        };

        for axis in [Direction::PosX, Direction::PosY, Direction::PosZ] {
            for slice_i in 1..CHUNK_HEIGHT + 1 {
                let mut masks_up = HashMap::<TextureId, [u32; CHUNK_HEIGHT]>::new();
                let mut masks_down = HashMap::<TextureId, [u32; CHUNK_HEIGHT]>::new();

                for col_i in 1..CHUNK_HEIGHT + 1 {
                    for block_i in 1..CHUNK_HEIGHT + 1 {
                        let top_voxel = get_voxel(axis, slice_i + 1, col_i, block_i);
                        let current_voxel = get_voxel(axis, slice_i, col_i, block_i);
                        let bottom_voxel = get_voxel(axis, slice_i - 1, col_i, block_i);

                        let Some(id) = current_voxel else {
                            continue;
                        };

                        let texture = &block_map.get_properties_by_id(id).unwrap().texture;

                        if let Some(texture_id) = texture.get_by_direction(axis) {
                            let mut up_mask = masks_up.remove(&texture_id).unwrap_or_default();

                            if top_voxel.is_none() {
                                up_mask[col_i - 1] |= 1u32 << (block_i - 1);
                            }

                            masks_up.insert(texture_id, up_mask);
                        }

                        if let Some(texture_id) = texture.get_by_direction((axis as u8 + 1).into())
                        {
                            let mut down_mask = masks_down.remove(&texture_id).unwrap_or_default();

                            if bottom_voxel.is_none() {
                                down_mask[col_i - 1] |= 1u32 << (block_i - 1);
                            }

                            masks_down.insert(texture_id, down_mask);
                        }
                    }
                }

                for (id, mut mask) in masks_up {
                    let faces = build_faces(&mut mask, (slice_i - 1) as u8, id);

                    match axis {
                        Direction::PosX => {
                            mesh.x.extend(faces);
                        }
                        Direction::PosY => {
                            mesh.y.extend(faces);
                        }
                        Direction::PosZ => {
                            mesh.z.extend(faces);
                        }
                        _ => panic!(),
                    }
                }

                for (id, mut mask) in masks_down {
                    let faces = build_faces(&mut mask, (slice_i - 1) as u8, id);

                    match axis {
                        Direction::PosX => {
                            mesh.neg_x.extend(faces);
                        }
                        Direction::PosY => {
                            mesh.neg_y.extend(faces);
                        }
                        Direction::PosZ => {
                            mesh.neg_z.extend(faces);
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
