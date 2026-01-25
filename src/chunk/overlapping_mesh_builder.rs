use crate::chunk::{
    BlockId, BlockMap, CHUNK_HEIGHT,
    mesh_builder::{ChunkMatrix, Direction, Face, MeshBuilder, VoxelMesh},
};

struct Mask {
    target: [bool; CHUNK_HEIGHT * CHUNK_HEIGHT],
    upper: [bool; CHUNK_HEIGHT * CHUNK_HEIGHT],
}

struct Builder<'a> {
    block_map: &'a BlockMap,
    matrix: ChunkMatrix<'a>,
}

impl<'a> Builder<'a> {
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

pub struct OverlappingMeshBuilder;

impl MeshBuilder for OverlappingMeshBuilder {
    fn build_mesh(&mut self, block_map: &BlockMap, matrix: ChunkMatrix) -> VoxelMesh {
        let mut mesh = VoxelMesh::new();

        let builder = Builder { block_map, matrix };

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
                    Direction::X => builder.mask_x(shift),
                    Direction::NegX => builder.mask_neg_x(shift),
                    Direction::Y => builder.mask_y(shift),
                    Direction::NegY => builder.mask_neg_y(shift),
                    Direction::Z => builder.mask_z(shift),
                    Direction::NegZ => builder.mask_neg_z(shift),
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
                            end_v += Builder::expand_forward(
                                &mut mask,
                                end_v + 1,
                                start_h,
                                end_h - start_h,
                            );
                        }

                        if end_h < (CHUNK_HEIGHT - 1) as u16 {
                            end_h += Builder::expand_right(
                                &mut mask,
                                start_v,
                                end_h + 1,
                                end_v - start_v,
                            );
                        }

                        if start_v > 0 {
                            start_v -= Builder::expand_backward(
                                &mut mask,
                                start_v - 1,
                                start_h,
                                end_h - start_h,
                            );
                        }

                        if start_h > 0 {
                            start_h -= Builder::expand_left(
                                &mut mask,
                                start_v,
                                start_h - 1,
                                end_v - start_v,
                            );
                        }

                        let face = match direction {
                            Direction::X => Face::from_x(),
                            Direction::NegX => Face::from_neg_x(),
                            Direction::Y => Face::from_y(),
                            Direction::NegY => Face::from_neg_y(),
                            Direction::Z => Face::from_z(),
                            Direction::NegZ => Face::from_neg_z(),
                        };

                        mesh.push(
                            face.start(start_v as u8, start_h as u8)
                                .end(end_v as u8, end_h as u8)
                                .shift(shift as u8),
                        );
                    }
                }
            }
        }

        mesh
    }
}
