use bevy::{prelude::*, window::PrimaryWindow};

use super::MapCursorPosition;

pub(super) fn update_map_cursor(
    windows: Query<&Window, With<PrimaryWindow>>,
    cameras: Query<(&Camera, &GlobalTransform), With<Camera2d>>,
    mut pos: ResMut<MapCursorPosition>,
) {
    if let Ok(window) = windows.single()
        && let Some(cursor) = window.cursor_position()
        && let Ok((camera, transform)) = cameras.single()
        && let Some(viewport) = camera.logical_viewport_rect()
        && viewport.contains(cursor)
        && let Ok(world) = camera.viewport_to_world_2d(transform, cursor)
    {
        *pos = MapCursorPosition {
            x: world.x,
            y: world.y,
            is_over_map: true,
        };
    } else {
        pos.is_over_map = false;
    }
}
