use bevy::prelude::*;

use crate::atlas::Atlas;

#[derive(Component)]
pub struct Fps;

#[derive(Component)]
pub struct Slot(pub usize);

pub fn fps() -> impl Bundle {
    (
        Fps,
        Text::new("fps"),
        Node {
            position_type: PositionType::Absolute,
            top: px(8),
            left: px(8),
            ..default()
        },
    )
}

pub fn cross() -> impl Bundle {
    (
        Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(100),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        children![(
            Node {
                width: px(14),
                height: px(14),
                border: UiRect::all(px(2)),
                ..default()
            },
            BorderColor::all(Color::WHITE),
        )],
    )
}

pub fn bar() -> impl Bundle {
    Node {
        position_type: PositionType::Absolute,
        bottom: px(16),
        width: percent(100),
        justify_content: JustifyContent::Center,
        ..default()
    }
}

pub fn slot(i: usize) -> impl Bundle {
    (
        Slot(i),
        Node {
            width: px(52),
            height: px(52),
            margin: UiRect::all(px(2)),
            border: UiRect::all(px(3)),
            ..default()
        },
        BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.4)),
        outline(false),
    )
}

pub fn icon(atlas: &Atlas, id: u8) -> impl Bundle {
    (
        Node {
            width: percent(100),
            height: percent(100),
            ..default()
        },
        ImageNode {
            image: atlas.image.clone(),
            rect: Some(atlas.rect(id)),
            ..default()
        },
    )
}

pub fn outline(selected: bool) -> BorderColor {
    match selected {
        true => BorderColor::all(Color::WHITE),
        false => BorderColor::all(Color::srgba(1.0, 1.0, 1.0, 0.25)),
    }
}
