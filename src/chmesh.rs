use bevy::{
    prelude::*,
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology},
};

use crate::chunk::Chunk;

pub fn build(chunk: &Chunk, palette: &[Color]) -> Mesh {
    let faces: [(IVec3, [[f32; 3]; 4]); 6] = [
        (
            IVec3::X,
            [
                [1.0, 0.0, 1.0],
                [1.0, 0.0, 0.0],
                [1.0, 1.0, 0.0],
                [1.0, 1.0, 1.0],
            ],
        ),
        (
            IVec3::NEG_X,
            [
                [0.0, 0.0, 0.0],
                [0.0, 0.0, 1.0],
                [0.0, 1.0, 1.0],
                [0.0, 1.0, 0.0],
            ],
        ),
        (
            IVec3::Y,
            [
                [0.0, 1.0, 1.0],
                [1.0, 1.0, 1.0],
                [1.0, 1.0, 0.0],
                [0.0, 1.0, 0.0],
            ],
        ),
        (
            IVec3::NEG_Y,
            [
                [0.0, 0.0, 0.0],
                [1.0, 0.0, 0.0],
                [1.0, 0.0, 1.0],
                [0.0, 0.0, 1.0],
            ],
        ),
        (
            IVec3::Z,
            [
                [0.0, 0.0, 1.0],
                [1.0, 0.0, 1.0],
                [1.0, 1.0, 1.0],
                [0.0, 1.0, 1.0],
            ],
        ),
        (
            IVec3::NEG_Z,
            [
                [1.0, 0.0, 0.0],
                [0.0, 0.0, 0.0],
                [0.0, 1.0, 0.0],
                [1.0, 1.0, 0.0],
            ],
        ),
    ];
    let mut poss = Vec::new();
    let mut norms = Vec::new();
    let mut cols = Vec::new();
    let mut inds = Vec::new();
    for y in 0..chunk.dim.y as i32 {
        for z in 0..chunk.dim.z as i32 {
            for x in 0..chunk.dim.x as i32 {
                let pos = IVec3::new(x, y, z);
                let id = chunk.get(pos);
                if id == 0 {
                    continue;
                }
                let rgba = palette[id as usize - 1].to_linear().to_f32_array();
                for (norm, corners) in &faces {
                    if chunk.get(pos + *norm) != 0 {
                        continue;
                    }
                    let base = poss.len() as u32;
                    for c in corners {
                        poss.push([x as f32 + c[0], y as f32 + c[1], z as f32 + c[2]]);
                        norms.push(norm.as_vec3().to_array());
                        cols.push(rgba);
                    }
                    inds.extend([base, base + 1, base + 2, base, base + 2, base + 3]);
                }
            }
        }
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, poss)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, norms)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, cols)
    .with_inserted_indices(Indices::U32(inds))
}
