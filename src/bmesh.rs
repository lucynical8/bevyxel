use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};

use crate::{atlas::Atlas, chunk::Chunk};

pub fn build(chunk: &Chunk, atlas: &Atlas) -> Mesh {
    #[rustfmt::skip]
    let faces: [(IVec3, [[f32; 3]; 4]); 6] = [
        (IVec3::X, [[1.0, 0.0, 1.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0], [1.0, 1.0, 1.0]]),
        (IVec3::NEG_X, [[0.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, 1.0, 1.0], [0.0, 1.0, 0.0]]),
        (IVec3::Y, [[0.0, 1.0, 1.0], [1.0, 1.0, 1.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0]]),
        (IVec3::NEG_Y, [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 0.0, 1.0], [0.0, 0.0, 1.0]]),
        (IVec3::Z, [[0.0, 0.0, 1.0], [1.0, 0.0, 1.0], [1.0, 1.0, 1.0], [0.0, 1.0, 1.0]]),
        (IVec3::NEG_Z, [[1.0, 0.0, 0.0], [0.0, 0.0, 0.0], [0.0, 1.0, 0.0], [1.0, 1.0, 0.0]]),
    ];
    let corneruvs = [[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]];
    let mut poss = Vec::new();
    let mut norms = Vec::new();
    let mut uvs = Vec::new();
    let mut inds = Vec::new();
    for (pos, id) in chunk.solids() {
        let (u0, u1) = atlas.span(id);
        for (norm, corners) in &faces {
            if chunk.get(pos + *norm) != 0 {
                continue;
            }
            let base = poss.len() as u32;
            for (c, uv) in corners.iter().zip(&corneruvs) {
                poss.push([
                    pos.x as f32 + c[0],
                    pos.y as f32 + c[1],
                    pos.z as f32 + c[2],
                ]);
                norms.push(norm.as_vec3().to_array());
                uvs.push([u0 + (u1 - u0) * uv[0], uv[1]]);
            }
            inds.extend([base, base + 1, base + 2, base, base + 2, base + 3]);
        }
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, poss)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, norms)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
    .with_inserted_indices(Indices::U32(inds))
}
