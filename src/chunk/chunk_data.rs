use bevy::log::{Level, tracing::span};

use crate::chunk::block_map::BlockId;

pub const CHUNK_HEIGHT: usize = 32;
pub const CHUNK_CAPACITY: usize = CHUNK_HEIGHT * CHUNK_HEIGHT * CHUNK_HEIGHT;

#[derive(Debug)]
pub struct ChunkData {
    data: [u16; CHUNK_CAPACITY],
}

impl ChunkData {
    fn index(x: u8, y: u8, z: u8) -> usize {
        let x = x as usize;
        let y = y as usize;
        let z = z as usize;

        x + y * CHUNK_HEIGHT + z * CHUNK_HEIGHT * CHUNK_HEIGHT
    }

    /// returns `true` if all blocks in chunk are the same
    #[tracing::instrument(skip_all)]
    pub fn is_filled(&self) -> bool {
        let init_id = self.data[0];

        for id in self.data {
            if id != init_id {
                return false;
            }
        }

        true
    }

    pub fn filled(get_block: impl Fn(u8, u8, u8) -> BlockId) -> Self {
        let mut chunk = ChunkData {
            data: [0; CHUNK_CAPACITY],
        };

        for x in 0..CHUNK_HEIGHT as u8 {
            for y in 0..CHUNK_HEIGHT as u8 {
                for z in 0..CHUNK_HEIGHT as u8 {
                    chunk.data[Self::index(x, y, z)] = get_block(x, y, z).0;
                }
            }
        }

        chunk
    }

    pub fn get_block(&self, x: u8, y: u8, z: u8) -> BlockId {
        span!(Level::TRACE, "is_filled");
        BlockId(self.data[Self::index(x, y, z)])
    }

    pub fn try_get_block(&self, x: u8, y: u8, z: u8) -> Option<BlockId> {
        Some(BlockId(*self.data.get(Self::index(x, y, z))?))
    }
}
