use bevy::{
    prelude::*,
    camera::primitives::Aabb,
    window::{CursorGrabMode, CursorOptions, PrimaryWindow},
};

use crate::{atlas::Atlas, chunk::Chunk, bmesh, camera, raycast};

pub struct Player;

impl Plugin for Player {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, edit.before(camera::control));
    }
}

fn edit(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    buttons: Res<ButtonInput<MouseButton>>,
    camera: Single<&Transform, With<Camera3d>>,
    cursor: Single<&CursorOptions, With<PrimaryWindow>>,
    chunk: Single<(Entity, &mut Chunk, &Mesh3d, &Transform)>,
    settings: Res<camera::Settings>,
    atlas: Res<Atlas>,
) {
    let id = 3;
    let destroy = buttons.just_pressed(MouseButton::Left);
    let place = buttons.just_pressed(MouseButton::Right);
    if cursor.grab_mode != CursorGrabMode::Locked || !(destroy || place) {
        return;
    }
    let (ent, mut chunk, mesh, tf) = chunk.into_inner();
    let inv = tf.compute_affine().inverse();
    let org = inv.transform_point3(camera.translation);
    let dir = inv.transform_vector3(*camera.forward());
    let Some((pos, norm)) = raycast::cast(org, dir, settings.reach, |p| chunk.get(p) != 0) else {
        return;
    };
    if destroy {
        chunk.set(pos, 0);
    } else if norm != IVec3::ZERO && pos + norm != org.floor().as_ivec3() {
        chunk.set(pos + norm, id);
    }
    meshes.insert(&mesh.0, bmesh::build(&chunk, &atlas)).ok();
    commands.entity(ent).remove::<Aabb>();
}
