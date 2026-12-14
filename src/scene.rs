use bevy::prelude::*;

use crate::{chmesh, chunk::Chunk};

pub fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let palette = [
        Color::srgb(0.30, 0.40, 0.40),
        Color::srgb(0.45, 0.50, 0.50),
        Color::WHITE,
    ];
    let mut chunk = Chunk::new(UVec3::new(16, 5, 16));
    chunk.set(IVec3::new(8, 1, 8), 3);
    for x in 2..=14 {
        for z in 2..=14 {
            chunk.set(IVec3::new(x, 0, z), ((x + z) & 1) as u8 + 1);
        }
    }
    for x in 5..=11 {
        for y in 1..=4 {
            if x != 5 && x != 11 && y != 4 {
                continue;
            }
            chunk.set(IVec3::new(x, y, 5), 3);
        }
    }
    commands.spawn((
        Mesh3d(meshes.add(chmesh::build(&chunk, &palette))),
        MeshMaterial3d(materials.add(Color::WHITE)),
        Transform::from_xyz(-8.5, -1.5, -8.5),
    ));
}
