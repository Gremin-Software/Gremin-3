use crate::domain::entities::Debris;
use bevy::prelude::*;

#[derive(Component)]
pub struct DebrisInstance {
    pub debris: Debris,
}

pub fn spawn_debris_particles(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<StandardMaterial>>,
    x: f32,
    y: f32,
    z: f32,
) {
    let debris = crate::domain::services::generate_debris(x, y, z);
    let mesh = meshes.add(Cuboid::new(0.15, 0.15, 0.15));
    let material = materials.add(StandardMaterial {
        base_color: Color::srgb(1.0, 0.3, 0.3),
        ..default()
    });

    for d in debris {
        commands.spawn((
            Mesh3d(mesh.clone()),
            MeshMaterial3d(material.clone()),
            Transform::from_xyz(d.pos_x, d.pos_y, d.pos_z),
            DebrisInstance { debris: d },
        ));
    }
}

pub fn update_debris(
    mut commands: Commands,
    time: Res<Time>,
    mut debris_query: Query<(Entity, &mut DebrisInstance, &mut Transform)>,
) {
    for (entity, mut debris_instance, mut transform) in debris_query.iter_mut() {
        debris_instance.debris.update(time.delta_secs());

        transform.translation.x = debris_instance.debris.pos_x;
        transform.translation.y = debris_instance.debris.pos_y;
        transform.translation.z = debris_instance.debris.pos_z;

        if debris_instance.debris.is_expired() || debris_instance.debris.pos_y < -10.0 {
            commands.entity(entity).despawn();
        }
    }
}
