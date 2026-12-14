use bevy::prelude::*;

use crate::{atlas, bmesh, chunk::Chunk};

pub fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let atlas = atlas::make(&mut images);
    let mut chunk = Chunk::new();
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
    let mesh = meshes.add(bmesh::build(&chunk, &atlas));
    let material = StandardMaterial {
        base_color_texture: Some(atlas.image.clone()),
        perceptual_roughness: 1.0,
        ..default()
    };
    commands.insert_resource(atlas);
    commands.spawn((
        chunk,
        Mesh3d(mesh),
        MeshMaterial3d(materials.add(material)),
        Transform::from_xyz(-8.5, -1.5, -8.5),
    ));
}
