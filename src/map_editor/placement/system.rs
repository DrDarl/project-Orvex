use bevy::prelude::*;
use project_orvex::base::cursor::MapCursorPosition;

use super::{entities::Block, resources::Holo};

fn block(color: Color, position: Vec3) -> Block {
    Block {
        sprite: Sprite::from_color(color, Vec2::splat(32.0)),
        transform: Transform::from_translation(position),
    }
}

pub(super) fn setup_blocks(mut commands: Commands) {
    commands.spawn(block(Color::srgba(0.55, 0.2, 0.3, 0.65), Vec3::ZERO));
    commands.spawn((
        Holo,
        block(Color::srgba(1.0, 0.0, 0.0, 1.0), Vec3::ZERO),
        Visibility::Hidden,
    ));
}

pub(super) fn spawn_random_block(
    keys: Res<ButtonInput<KeyCode>>,
    mut commands: Commands,
    // Как и движение, ввод с пробела действует при одной камере редактора.
    _camera: Single<&Camera2d>,
) {
    if keys.pressed(KeyCode::Space) {
        commands.spawn(block(
            Color::srgba(
                rand::random_range(0.0_f32..1.0),
                rand::random_range(0.0_f32..1.0),
                rand::random_range(0.0_f32..1.0),
                rand::random_range(0.0_f32..1.0),
            ),
            Vec3::new(
                rand::random_range(-256.0_f32..256.0),
                rand::random_range(-256.0_f32..256.0),
                rand::random_range(-256.0_f32..256.0),
            ),
        ));
    }
}

pub(super) fn hologram_block(
    mut commands: Commands,
    holo: Single<(&mut Transform, &mut Visibility), With<Holo>>,
    keys: Res<ButtonInput<KeyCode>>,
    pos: Res<MapCursorPosition>,
) {
    let (mut transform, mut visibility) = holo.into_inner();
    let cursor = Vec3::new(pos.x, pos.y, 0.0);

    if keys.just_pressed(KeyCode::KeyE) {
        visibility.toggle_inherited_hidden();
        let enabled = *visibility != Visibility::Hidden;
        println!("{enabled}");
        if enabled {
            transform.translation = cursor;
        }
        return;
    }
    if *visibility == Visibility::Hidden || !pos.is_over_map {
        return;
    }

    transform.translation = cursor;
    if keys.just_pressed(KeyCode::AltLeft) {
        commands.spawn(block(Color::srgba(0.0, 0.0, 0.0, 1.0), cursor));
    }
}
