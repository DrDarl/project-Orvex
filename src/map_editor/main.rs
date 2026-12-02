mod camera;
mod placement;
mod ui;

use bevy::prelude::*;
use project_orvex::base::cursor::MapCursorPlugin;

use camera::EditorCameraPlugin;
use placement::PlacementPlugin;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Map Editor".into(),
                resolution: (1280, 720).into(),
                ..default()
            }),
            ..default()
        }))
        .add_plugins((MapCursorPlugin, EditorCameraPlugin, PlacementPlugin))
        .run();
}
