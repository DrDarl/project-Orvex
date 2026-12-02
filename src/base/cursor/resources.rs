use bevy::prelude::*;

/// The last known world coordinates of the cursor on the 2D map.
#[derive(Resource, Default)]
pub struct MapCursorPosition {
    pub x: f32,
    pub y: f32,
    /// Whether `x` and `y` describe the cursor in the current frame.
    pub is_over_map: bool,
}
