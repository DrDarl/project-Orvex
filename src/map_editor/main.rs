use bevy::{camera, input::{common_conditions::input_just_pressed, keyboard::Key}, prelude::*, render::render_resource::ShaderType, state::commands};

fn main() {
	App::new()
		.add_plugins(DefaultPlugins.set(WindowPlugin{
			primary_window: Some(Window { 
				title: "Map Editor".into(),
				resolution: (1280, 720).into(), ..default() }), // https://docs.rs/bevy_window/0.18.1/bevy_window/struct.Window.html#fields
			..default()
		}))
		.add_systems(Startup, setup)
		.add_systems(Update, control)
		.run();
}

fn setup(mut commands: Commands) {
	commands.spawn(Camera2d);
	commands.spawn((
		Sprite::from_color(Color::srgba(0.55, 0.2, 0.3, 0.65), Vec2::splat(32.0)), 
		Transform::from_xyz(0.0, 0.0, 0.0)
	));
}

fn control(keys: Res<ButtonInput<KeyCode>>, mut commands: Commands, time: Res<Time>, mut camera: Single<&mut Transform, With<Camera2d>>) {
	
	let step = 300.0 * time.delta_secs();

	if (keys.pressed(KeyCode::Space)) {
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

	if (keys.pressed(KeyCode::KeyW)) {camera.translation.y += step;}
	if (keys.pressed(KeyCode::KeyA)) {camera.translation.x -= step;}
	if (keys.pressed(KeyCode::KeyS)) {camera.translation.y -= step;}
	if (keys.pressed(KeyCode::KeyD)) {camera.translation.x += step;}

	if (keys.pressed(KeyCode::KeyW) && keys.pressed(KeyCode::ShiftLeft)) {camera.translation.y += step * 2.0;}
	if (keys.pressed(KeyCode::KeyA) && keys.pressed(KeyCode::ShiftLeft)) {camera.translation.x -= step * 2.0;}
	if (keys.pressed(KeyCode::KeyS) && keys.pressed(KeyCode::ShiftLeft)) {camera.translation.y -= step * 2.0;}
	if (keys.pressed(KeyCode::KeyD) && keys.pressed(KeyCode::ShiftLeft)) {camera.translation.x += step * 2.0;}
}