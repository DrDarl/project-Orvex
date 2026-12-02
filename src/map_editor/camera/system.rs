use bevy::prelude::*;

pub(super) fn spawn_camera(mut commands: Commands) {
    commands.spawn(Camera2d);
}

pub(super) fn move_camera(
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    mut camera: Single<&mut Transform, With<Camera2d>>,
) {
    let step = 300.0 * time.delta_secs();

    if keys.pressed(KeyCode::KeyW) {
        camera.translation.y += step;
    }
    if keys.pressed(KeyCode::KeyA) {
        camera.translation.x -= step;
    }
    if keys.pressed(KeyCode::KeyS) {
        camera.translation.y -= step;
    }
    if keys.pressed(KeyCode::KeyD) {
        camera.translation.x += step;
    }

    if keys.pressed(KeyCode::KeyW) && keys.pressed(KeyCode::ShiftLeft) {
        camera.translation.y += step * 2.0;
    }
    if keys.pressed(KeyCode::KeyA) && keys.pressed(KeyCode::ShiftLeft) {
        camera.translation.x -= step * 2.0;
    }
    if keys.pressed(KeyCode::KeyS) && keys.pressed(KeyCode::ShiftLeft) {
        camera.translation.y -= step * 2.0;
    }
    if keys.pressed(KeyCode::KeyD) && keys.pressed(KeyCode::ShiftLeft) {
        camera.translation.x += step * 2.0;
    }
}
