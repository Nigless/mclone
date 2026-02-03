use crate::chunk::{
    BlockMap, TextureId,
    chunk_data::CHUNK_HEIGHT,
    mesh_builder::{ChunkMatrix, Face, MeshBuilder, VoxelMesh},
};

#[derive(Debug)]
pub struct GreedyMeshBuilder;

impl MeshBuilder for GreedyMeshBuilder {
    fn build_mesh<'a>(&mut self, block_map: &BlockMap, matrix: ChunkMatrix<'a>) -> VoxelMesh {
        let mut mesh = VoxelMesh::new();

        if matrix.is_filled() {
            return mesh;
        };

        let mut solid_voxels = [[[0u32; CHUNK_HEIGHT]; 34]; 3];

        fn set_solid(
            solid_voxels: &mut [[[u32; CHUNK_HEIGHT]; 34]; 3],
            x: usize,
            y: usize,
            z: usize,
        ) {
            if y <= CHUNK_HEIGHT && y > 0 && z <= CHUNK_HEIGHT && z > 0 {
                solid_voxels[0][x][z - 1] |= 1u32 << (y - 1);
            }

            if z <= CHUNK_HEIGHT && z > 0 && x <= CHUNK_HEIGHT && x > 0 {
                solid_voxels[1][y][z - 1] |= 1u32 << (x - 1);
            }

            if x <= CHUNK_HEIGHT && x > 0 && y <= CHUNK_HEIGHT && y > 0 {
                solid_voxels[2][z][x - 1] |= 1u32 << (y - 1);
            }
        }

        for x in 0..CHUNK_HEIGHT + 2 {
            for y in 0..CHUNK_HEIGHT + 2 {
                for z in 0..CHUNK_HEIGHT + 2 {
                    let Some(id) = matrix.get_block(x as i8 - 1, y as i8 - 1, z as i8 - 1) else {
                        continue;
                    };

                    if block_map.get_properties_by_id(id).unwrap().is_solid {
                        set_solid(&mut solid_voxels, x, y, z)
                    }
                }
            }
        }

        for axis in 0..solid_voxels.len() {
            let axis_col = solid_voxels[axis];

            for slice in 0..CHUNK_HEIGHT {
                let mut up_mask = [0u32; CHUNK_HEIGHT];
                let mut down_mask = [0u32; CHUNK_HEIGHT];

                for i in 0..CHUNK_HEIGHT {
                    let top_slice = axis_col[slice + 2];
                    let current_slice = axis_col[slice + 1];
                    let bottom_slice = axis_col[slice];

                    up_mask[i] = (!top_slice[i]) & current_slice[i];
                    down_mask[i] = (!bottom_slice[i]) & current_slice[i];
                }

                let up_faces = build_faces(&mut up_mask, slice as u8, TextureId(1));
                let down_faces = build_faces(&mut down_mask, slice as u8, TextureId(1));

                match axis {
                    0 => {
                        mesh.x.extend(up_faces);
                        mesh.neg_x.extend(down_faces);
                    }
                    1 => {
                        mesh.y.extend(up_faces);
                        mesh.neg_y.extend(down_faces);
                    }
                    2 => {
                        mesh.z.extend(up_faces);
                        mesh.neg_z.extend(down_faces);
                    }
                    _ => (),
                };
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
