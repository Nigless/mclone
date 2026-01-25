use crate::chunk::{
    BlockMap, CHUNK_HEIGHT,
    mesh_builder::{ChunkMatrix, Face, MeshBuilder, VoxelMesh},
};

pub struct SimpleMeshBuilder;

impl MeshBuilder for SimpleMeshBuilder {
    fn build_mesh(&mut self, block_map: &BlockMap, matrix: ChunkMatrix) -> VoxelMesh {
        let mut mesh = VoxelMesh::new();

        let get_block = |x: i16, y: i16, z: i16| {
            let id = matrix.get_block(x, y, z);

            block_map.get_properties_by_id(id).unwrap()
        };

        for x in 0..CHUNK_HEIGHT as i16 {
            for y in 0..CHUNK_HEIGHT as i16 {
                for z in 0..CHUNK_HEIGHT as i16 {
                    if !get_block(x, y, z).is_solid {
                        continue;
                    };

                    if !get_block(x + 1, y, z).is_solid {
                        mesh.push(Face::from_x().shift(x as u8).quad(y as u8, z as u8));
                    }

                    if !get_block(x - 1, y, z).is_solid {
                        mesh.push(Face::from_neg_x().shift(x as u8).quad(y as u8, z as u8));
                    }

                    if !get_block(x, y + 1, z).is_solid {
                        mesh.push(Face::from_y().shift(y as u8).quad(x as u8, z as u8));
                    }

                    if !get_block(x, y - 1, z).is_solid {
                        mesh.push(Face::from_neg_y().shift(y as u8).quad(x as u8, z as u8));
                    }

                    if !get_block(x, y, z + 1).is_solid {
                        mesh.push(Face::from_z().shift(z as u8).quad(x as u8, y as u8));
                    }

                    if !get_block(x, y, z - 1).is_solid {
                        mesh.push(Face::from_neg_z().shift(z as u8).quad(x as u8, y as u8));
                    }
                }
            }
        }

        mesh
    }
}
