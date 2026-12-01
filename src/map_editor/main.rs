use bevy::{input::common_conditions::input_just_pressed, prelude::*};
use project_orvex::base::cursor::{MapCursorPlugin, MapCursorPosition, UpdateMapCursor};
mod components; mod menu;
use crate::{components::*, menu::*};

fn main() {
	App::new()
		.add_plugins(DefaultPlugins.set(WindowPlugin{
			primary_window: Some(Window { 
				title: "Map Editor".into(),
				resolution: (1280, 720).into(), ..default() }), // https://docs.rs/bevy_window/0.18.1/bevy_window/struct.Window.html#fields
			..default()
		}))
		.add_plugins(MapCursorPlugin)
		.add_systems(Startup, setup)
		.add_systems(Update, control)
		.add_systems(PostUpdate, hologram_block)
		.run();
}

fn setup(mut commands: Commands) {
	commands.spawn(Camera2d);
	commands.spawn((
		Sprite::from_color(Color::srgba(0.55, 0.2, 0.3, 0.65), Vec2::splat(32.0)), 
		Transform::from_xyz(0.0, 0.0, 0.0)
	));
}

fn control(keys: Res<ButtonInput<KeyCode>>,
	mut commands: Commands,
	time: Res<Time>,
	mut camera: Single<&mut Transform, With<Camera2d>>,
	pos: Res<MapCursorPosition>) {
	let step = 300.0 * time.delta_secs();

	if keys.pressed(KeyCode::Space) {
		commands.spawn((Sprite::from_color(
			Color::srgba(
				rand::random_range(0.0_f32..1.0), // Red
				rand::random_range(0.0_f32..1.0), // Green
				rand::random_range(0.0_f32..1.0), // Blue
				rand::random_range(0.0_f32..1.0)), // Alpha
			Vec2::splat(32.0) // Size
			), Transform::from_xyz(
				rand::random_range(-256.0_f32..256.0),
				rand::random_range(-256.0_f32..256.0),
				rand::random_range(-256.0_f32..256.0))
			));
	}

	if keys.pressed(KeyCode::KeyW) {camera.translation.y += step;}
	if keys.pressed(KeyCode::KeyA) {camera.translation.x -= step;}
	if keys.pressed(KeyCode::KeyS) {camera.translation.y -= step;}
	if keys.pressed(KeyCode::KeyD) {camera.translation.x += step;}

	if keys.pressed(KeyCode::KeyW) && keys.pressed(KeyCode::ShiftLeft) {camera.translation.y += step * 2.0;}
	if keys.pressed(KeyCode::KeyA) && keys.pressed(KeyCode::ShiftLeft) {camera.translation.x -= step * 2.0;}
	if keys.pressed(KeyCode::KeyS) && keys.pressed(KeyCode::ShiftLeft) {camera.translation.y -= step * 2.0;}
	if keys.pressed(KeyCode::KeyD) && keys.pressed(KeyCode::ShiftLeft) {camera.translation.x += step * 2.0;}
}

fn hologram_block (mut commands: Commands,
	mut holos: Query<(Entity, &mut Transform), With<Holo>>,
	keys: Res<ButtonInput<KeyCode>>,
	mut enabled: Local<bool>,
	pos: Res<MapCursorPosition>) {

	if keys.just_pressed(KeyCode::KeyE) {
		*enabled = !*enabled;
		println!("{}", *enabled);
		if holos.is_empty(){
			commands.spawn((Sprite::from_color(Color::srgba(1.0, 0.0, 0.0, 1.0), Vec2::splat(32.0)), Transform::from_xyz(pos.x, pos.y, 0.0), Holo));
		} else {
			    for (entity, _) in &holos {
			    	commands.entity(entity).despawn();
			    }
		}
	}
	if *enabled == true && pos.is_over_map {
		for (_, mut transform) in &mut holos {
			transform.translation.x = pos.x;
			transform.translation.y = pos.y;
//			if keys.just_pressed(KeyCode::Tab) {commands.run_system_cached(create_object);}
			if keys.just_pressed(KeyCode::AltLeft) {
				commands.spawn((Sprite::from_color(Color::srgba(0.0, 0.0, 0.0, 1.0), Vec2::splat(32.0)), Transform::from_xyz(pos.x, pos.y, 0.0)));
			}
		}
	}
}