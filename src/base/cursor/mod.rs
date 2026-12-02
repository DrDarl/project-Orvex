mod resources;
mod system;

use bevy::{camera::CameraUpdateSystems, prelude::*, transform::TransformSystems};

pub use resources::MapCursorPosition;
use system::update_map_cursor;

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
