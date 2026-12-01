use bevy::{
    camera::CameraUpdateSystems, prelude::*, transform::TransformSystems, window::PrimaryWindow,
};

/// The last known world coordinates of the cursor on the 2D map.
#[derive(Resource, Default)]
pub struct MapCursorPosition {
    pub x: f32,
    pub y: f32,
    /// Whether `x` and `y` describe the cursor in the current frame.
    pub is_over_map: bool,
}

/// Run cursor consumers after this set in `PostUpdate` to read the current frame.
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct UpdateMapCursor;

pub struct MapCursorPlugin;

impl Plugin for MapCursorPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<MapCursorPosition>().add_systems(
            PostUpdate,
            update_map_cursor
                .in_set(UpdateMapCursor)
                .after(TransformSystems::Propagate)
                .after(CameraUpdateSystems),
        );
    }
}

fn update_map_cursor(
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
