use std::f32::consts::FRAC_PI_2;

use bevy::{
    prelude::*,
    input::mouse::AccumulatedMouseMotion,
    window::{CursorGrabMode, CursorOptions, PrimaryWindow},
};

pub struct Controls;

#[derive(Resource)]
pub struct Settings {
    pub reach: f32,
    pub speed: f32,
    pub sens: f32,
    pub fov: f32,
}

impl Plugin for Controls {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, control);
    }
}

pub fn control(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<AccumulatedMouseMotion>,
    buttons: Res<ButtonInput<MouseButton>>,
    mut camera: Single<&mut Transform, With<Camera3d>>,
    window: Single<(&Window, &mut CursorOptions), With<PrimaryWindow>>,
    settings: Res<Settings>,
) {
    let (window, mut cursor) = window.into_inner();
    if !window.focused || keys.just_pressed(KeyCode::Escape) {
        cursor.grab_mode = CursorGrabMode::None;
        cursor.visible = true;
        return;
    }
    if cursor.grab_mode == CursorGrabMode::None {
        if buttons.just_pressed(MouseButton::Left) {
            cursor.grab_mode = CursorGrabMode::Locked;
            cursor.visible = false;
        }
        return;
    }
    let (yaw, pitch, _) = camera.rotation.to_euler(EulerRot::YXZ);
    let yaw = yaw - mouse.delta.x * settings.sens;
    let limit = FRAC_PI_2 - 0.01;
    let pitch = (pitch - mouse.delta.y * settings.sens).clamp(-limit, limit);
    camera.rotation = Quat::from_euler(EulerRot::YXZ, yaw, pitch, 0.0);
    let mut dir = Vec3::ZERO;
    if keys.pressed(KeyCode::KeyW) {
        dir.z -= 1.0;
    }
    if keys.pressed(KeyCode::KeyS) {
        dir.z += 1.0;
    }
    if keys.pressed(KeyCode::KeyA) {
        dir.x -= 1.0;
    }
    if keys.pressed(KeyCode::KeyD) {
        dir.x += 1.0;
    }
    if keys.pressed(KeyCode::Space) {
        dir.y += 1.0;
    }
    if keys.pressed(KeyCode::ShiftLeft) {
        dir.y -= 1.0;
    }
    let dir = Quat::from_rotation_y(yaw) * dir.normalize_or_zero();
    camera.translation += dir * settings.speed * time.delta_secs();
}
