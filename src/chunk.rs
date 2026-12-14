use bevy::prelude::*;

#[derive(Component)]
pub struct Chunk {
    blocks: [u8; 4096],
}

impl Chunk {
    pub fn new() -> Self {
        Self { blocks: [0; 4096] }
    }

    pub fn get(&self, pos: IVec3) -> u8 {
        self.idx(pos).map_or(0, |i| self.blocks[i])
    }

    pub fn set(&mut self, pos: IVec3, id: u8) {
        if let Some(i) = self.idx(pos) {
            self.blocks[i] = id;
        }
    }

    pub fn solids(&self) -> impl Iterator<Item = (IVec3, u8)> + '_ {
        let blocks = self.blocks.iter().enumerate();
        blocks.filter(|(_, id)| **id != 0).map(|(i, id)| {
            let pos = IVec3::new((i & 15) as i32, (i >> 8) as i32, ((i >> 4) & 15) as i32);
            (pos, *id)
        })
    }

    fn idx(&self, pos: IVec3) -> Option<usize> {
        if pos.cmplt(IVec3::ZERO).any() || pos.cmpge(IVec3::splat(16)).any() {
            return None;
        }
        Some((pos.y << 8 | pos.z << 4 | pos.x) as usize)
    }
}
