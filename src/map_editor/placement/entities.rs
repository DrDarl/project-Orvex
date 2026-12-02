use bevy::prelude::*;

#[derive(Bundle)]
pub(super) struct Block {
    pub sprite: Sprite,
    pub transform: Transform,
}
