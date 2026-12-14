use bevy::{
    prelude::*,
    camera::primitives::Aabb,
    input::mouse::AccumulatedMouseScroll,
    window::{CursorGrabMode, CursorOptions, PrimaryWindow},
};

use crate::{atlas::Atlas, chunk::Chunk, bmesh, camera, raycast};

#[derive(Resource)]
pub struct Hotbar {
    pub slots: [u8; 9],
    pub sel: usize,
}

impl Default for Hotbar {
    fn default() -> Self {
        Self {
            slots: [3, 1, 2, 0, 0, 0, 0, 0, 0],
            sel: 0,
        }
    }
}

pub struct Player;

impl Plugin for Player {
    fn build(&self, app: &mut App) {
        app.init_resource::<Hotbar>()
            .add_systems(Update, (select.before(edit), edit.before(camera::control)));
    }
}

fn select(
    keys: Res<ButtonInput<KeyCode>>,
    scroll: Res<AccumulatedMouseScroll>,
    mut hotbar: ResMut<Hotbar>,
) {
    let digits = [
        KeyCode::Digit1,
        KeyCode::Digit2,
        KeyCode::Digit3,
        KeyCode::Digit4,
        KeyCode::Digit5,
        KeyCode::Digit6,
        KeyCode::Digit7,
        KeyCode::Digit8,
        KeyCode::Digit9,
    ];
    for (i, key) in digits.iter().enumerate() {
        if keys.just_pressed(*key) {
            hotbar.sel = i;
        }
    }
    if scroll.delta.y != 0.0 {
        let next = hotbar.sel as i32 - scroll.delta.y.signum() as i32;
        hotbar.sel = next.rem_euclid(9) as usize;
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
    hotbar: Res<Hotbar>,
    atlas: Res<Atlas>,
) {
    let id = hotbar.slots[hotbar.sel];
    let destroy = buttons.just_pressed(MouseButton::Left);
    let place = buttons.just_pressed(MouseButton::Right) && id != 0;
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
