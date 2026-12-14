use bevy::prelude::*;

pub fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let mesh = meshes.add(Cuboid::default());
    let block = materials.add(Color::WHITE);
    let floor = [
        materials.add(Color::srgb(0.30, 0.40, 0.40)),
        materials.add(Color::srgb(0.45, 0.50, 0.50)),
    ];
    commands.spawn((
        Mesh3d(mesh.clone()),
        MeshMaterial3d(block.clone()),
    ));
    for x in -6i32..=6 {
        for z in -6i32..=6 {
            let color = ((x + z) & 1) as usize;
            commands.spawn((
                Mesh3d(mesh.clone()),
                MeshMaterial3d(floor[color].clone()),
                Transform::from_xyz(x as f32, -1.0, z as f32),
            ));
        }
    }
    for x in -3i32..=3 {
        for y in 0..=3 {
            if x.abs() != 3 && y != 3 {
                continue;
            }
            commands.spawn((
                Mesh3d(mesh.clone()),
                MeshMaterial3d(block.clone()),
                Transform::from_xyz(x as f32, y as f32, -3.0),
            ));
        }
    }
}
