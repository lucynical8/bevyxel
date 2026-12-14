use bevy::prelude::*;

#[derive(Component)]
pub struct Chunk {
    pub dim: UVec3,
    pub pal: Vec<Color>,
    blocks: Vec<u8>,
}

impl Chunk {
    pub fn new(dim: UVec3, pal: Vec<Color>) -> Self {
        let len = (dim.x * dim.y * dim.z) as usize;
        Self {
            dim,
            pal,
            blocks: vec![0; len],
        }
    }

    pub fn get(&self, pos: IVec3) -> u8 {
        self.idx(pos).map_or(0, |i| self.blocks[i])
    }

    pub fn set(&mut self, pos: IVec3, id: u8) {
        if let Some(i) = self.idx(pos) {
            self.blocks[i] = id;
        }
    }

    fn idx(&self, pos: IVec3) -> Option<usize> {
        if pos.cmplt(IVec3::ZERO).any() || pos.cmpge(self.dim.as_ivec3()).any() {
            return None;
        }
        let p = pos.as_uvec3();
        Some(((p.y * self.dim.z + p.z) * self.dim.x + p.x) as usize)
    }
}
