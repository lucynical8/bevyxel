use bevy::{
    diagnostic::{DiagnosticsStore, FrameTimeDiagnosticsPlugin},
    prelude::*,
};

use crate::{
    atlas::Atlas,
    player::Hotbar,
    scene,
    widget::{self, Fps, Slot},
};

pub struct Ui;

impl Plugin for Ui {
    fn build(&self, app: &mut App) {
        app.add_plugins(FrameTimeDiagnosticsPlugin::default())
            .add_systems(Startup, setup.after(scene::setup))
            .add_systems(Update, (fps, hotbar));
    }
}

fn setup(mut commands: Commands, hotbar: Res<Hotbar>, atlas: Res<Atlas>) {
    commands.spawn(widget::fps());
    commands.spawn(widget::cross());
    commands.spawn(widget::bar()).with_children(|bar| {
        for (i, id) in hotbar.slots.iter().enumerate() {
            let mut slot = bar.spawn(widget::slot(i));
            if *id != 0 {
                slot.with_child(widget::icon(&atlas, *id));
            }
        }
    });
}

fn fps(
    time: Res<Time>,
    mut timer: Local<Timer>,
    diags: Res<DiagnosticsStore>,
    mut text: Single<&mut Text, With<Fps>>,
) {
    if timer.duration().is_zero() {
        *timer = Timer::from_seconds(0.5, TimerMode::Repeating);
    }
    if !timer.tick(time.delta()).just_finished() {
        return;
    }
    let fps = diags.get(&FrameTimeDiagnosticsPlugin::FPS);
    if let Some(value) = fps.and_then(|d| d.smoothed()) {
        text.0 = format!("fps {value:.0}");
    }
}

fn hotbar(hotbar: Res<Hotbar>, mut slots: Query<(&Slot, &mut BorderColor)>) {
    if !hotbar.is_changed() {
        return;
    }
    for (slot, mut border) in &mut slots {
        *border = widget::outline(slot.0 == hotbar.sel);
    }
}
