mod system;

use bevy::prelude::*;

pub(crate) struct EditorCameraPlugin;

impl Plugin for EditorCameraPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, system::spawn_camera)
            .add_systems(Update, system::move_camera);
    }
}
