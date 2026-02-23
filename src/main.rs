use bevy::{prelude::*, time::Virtual};

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_systems(Startup, setup)
        .add_systems(Update, rotate_cube)
        .run();
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(-2.0, 2.5, 5.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));

    commands.spawn((
        DirectionalLight::default(),
        Transform::default().looking_at(Vec3::new(-0.5, -1.0, -0.5), Vec3::Y),
    ));

    commands.spawn((
        Mesh3d(meshes.add(Cuboid::default())),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.2, 0.6, 0.8),
            ..default()
        })),
        Transform::default(),
        RotatingCube,
    ));
}

#[derive(Component)]
struct RotatingCube;

fn rotate_cube(mut query: Query<&mut Transform, With<RotatingCube>>, time: Res<Time<Virtual>>) {
    for mut transform in &mut query {
        transform.rotate_y(0.5 * time.delta_secs());
    }
}
