use bevy::prelude::*;

mod camera;
mod scene;

fn main() {
    App::new()
        .add_plugins((DefaultPlugins, camera::Controls))
        .insert_resource(camera::Settings {
            speed: 5.0,
            sens: 0.0035,
            fov: 80.0,
        })
        .insert_resource(ClearColor(Color::srgb(0.10, 0.15, 0.30)))
        .add_systems(Startup, (setup, scene::setup))
        .run();
}

fn setup(
    mut commands: Commands,
    settings: Res<camera::Settings>,
) {
    commands.spawn((PointLight::default(), Transform::from_xyz(4.0, 5.0, 4.0)));
    commands.spawn((
        Camera3d::default(),
        Projection::from(PerspectiveProjection {
            fov: settings.fov.to_radians(),
            ..default()
        }),
        Transform::from_xyz(3.0, 2.5, 4.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}
