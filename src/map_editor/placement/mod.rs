mod entities;
pub(crate) mod resources;
mod system;

use bevy::prelude::*;
use project_orvex::base::cursor::UpdateMapCursor;

pub(crate) struct PlacementPlugin;

impl Plugin for PlacementPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, system::setup_blocks)
            .add_systems(Update, system::spawn_random_block)
            .add_systems(PostUpdate, system::hologram_block.after(UpdateMapCursor));
    }
}
