use std::time::Duration;

use bevy::{
    input_focus::{AutoFocus, tab_navigation::TabIndex},
    prelude::*,
    text::{EditableText, TextCursorStyle, TextEditChange},
    time::DelayedCommandsExt,
    ui_widgets::{Activate, Button, ModalDialog, ModalDialogBarrier, RequestClose, TextInput},
};

use crate::components::CreateObj;

/// Открывает форму и передаёт обработчику нормализованный RGBA и размер стороны.
pub fn create_object(
    In(on_apply): In<fn(&mut World, [f32; 4], f32)>,
    mut commands: Commands,
    dialogs: Query<(), With<CreateObj>>,
) {
    if !dialogs.is_empty() {
        return;
    }

    let overlay = commands
        .spawn((
            CreateObj,
            ModalDialogBarrier,
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(Color::srgba(0.02, 0.03, 0.05, 0.65)),
            GlobalZIndex(100),
        ))
        .id();
    commands
        .entity(overlay)
        .observe(move |_: On<RequestClose>, mut commands: Commands| {
            commands.entity(overlay).try_despawn();
        });

    let panel = commands
        .spawn((
            ChildOf(overlay),
            ModalDialog,
            Node {
                width: px(404),
                max_width: percent(94),
                padding: UiRect::all(px(22)),
                row_gap: px(10),
                flex_direction: FlexDirection::Column,
                ..default()
            },
            BackgroundColor(Color::srgb(0.10, 0.13, 0.19)),
            children![(
                Text::new("Object settings"),
                TextFont {
                    font_size: FontSize::Px(22.0),
                    ..default()
                }
            )],
        ))
        .id();

    // Светлая и тёмная подложки помогают оценить прозрачность выбранного цвета.
    let preview_base = commands
        .spawn((
            ChildOf(panel),
            Node {
                height: px(44),
                ..default()
            },
            children![
                (
                    Node {
                        width: percent(50),
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.84, 0.87, 0.91))
                ),
                (
                    Node {
                        width: percent(50),
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.25, 0.29, 0.35))
                ),
            ],
        ))
        .id();
    let preview = commands
        .spawn((
            ChildOf(preview_base),
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                ..default()
            },
            BackgroundColor(Color::BLACK),
        ))
        .id();
    let palette = commands
        .spawn((
            ChildOf(panel),
            Node {
                flex_wrap: FlexWrap::Wrap,
                column_gap: px(5),
                row_gap: px(5),
                ..default()
            },
        ))
        .id();
    commands.spawn((ChildOf(panel), Text::new("RGBA (0-255)")));
    let channels = commands
        .spawn((
            ChildOf(panel),
            Node {
                column_gap: px(8),
                ..default()
            },
        ))
        .id();

    let fields = [
        (channels, "R", "0"),
        (channels, "G", "0"),
        (channels, "B", "0"),
        (channels, "A", "255"),
        (panel, "Size", "32"),
    ];
    let [red, green, blue, alpha, size] = fields.map(|(parent, label, initial)| {
        let field = commands
            .spawn((
                ChildOf(parent),
                Node {
                    flex_direction: FlexDirection::Column,
                    flex_grow: 1.0,
                    min_width: px(0),
                    row_gap: px(4),
                    ..default()
                },
                children![Text::new(label)],
            ))
            .id();
        let mut input = commands.spawn((
            ChildOf(field),
            TextInput,
            EditableText::new(initial),
            TextLayout::no_wrap(),
            TextCursorStyle {
                color: Color::WHITE,
                ..default()
            },
            TabIndex(0),
            Node {
                padding: UiRect::all(px(8)),
                min_width: px(0),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(Color::srgb(0.16, 0.21, 0.29)),
        ));
        if label == "R" {
            input.insert(AutoFocus);
        }
        input.id()
    });

    // parse::<f32> принимает целые строки вроде "32" и дроби вроде "32.5".
    let read_number = |world: &World, field| {
        world
            .get::<EditableText>(field)?
            .value()
            .to_string()
            .trim()
            .replace(',', ".")
            .parse::<f32>()
            .ok()
            .filter(|n| n.is_finite())
    };
    let read_color = move |world: &World| {
        let rgba = [
            read_number(world, red)?,
            read_number(world, green)?,
            read_number(world, blue)?,
            read_number(world, alpha)?,
        ];
        rgba.iter()
            .all(|value| (0.0..=255.0).contains(value))
            .then_some(rgba.map(|value| value / 255.0))
    };
    let update_preview = move |world: &mut World| {
        if let Some([r, g, b, a]) = read_color(world)
            && let Some(mut color) = world.get_mut::<BackgroundColor>(preview)
        {
            color.0 = Color::srgba(r, g, b, a);
        }
    };
    for field in [red, green, blue, alpha] {
        commands
            .entity(field)
            .observe(move |_: On<TextEditChange>, mut commands: Commands| {
                commands.queue(update_preview);
            });
    }

    let swatches: [[u8; 3]; 12] = [
        [0, 0, 0],
        [102, 112, 130],
        [255, 255, 255],
        [232, 63, 77],
        [248, 129, 47],
        [251, 203, 68],
        [142, 194, 65],
        [41, 165, 107],
        [40, 171, 184],
        [65, 117, 229],
        [126, 88, 217],
        [225, 78, 156],
    ];
    for [r, g, b] in swatches {
        commands
            .spawn((
                ChildOf(palette),
                Button,
                TabIndex(0),
                Node {
                    width: px(24),
                    height: px(24),
                    ..default()
                },
                BackgroundColor(Color::srgb_u8(r, g, b)),
            ))
            .observe(move |_: On<Activate>, mut commands: Commands| {
                commands.queue(move |world: &mut World| {
                    // Палитра меняет RGB, а прозрачность остаётся под управлением поля A.
                    for (field, value) in [red, green, blue].into_iter().zip([r, g, b]) {
                        if let Some(mut input) = world.get_mut::<EditableText>(field) {
                            input.editor_mut().set_text(&value.to_string());
                        }
                    }
                    update_preview(world);
                });
            });
    }

    let error = commands
        .spawn((
            ChildOf(panel),
            Text::default(),
            TextColor(Color::srgb(1.0, 0.55, 0.50)),
        ))
        .id();
    let actions = commands
        .spawn((
            ChildOf(panel),
            Node {
                justify_content: JustifyContent::End,
                column_gap: px(8),
                ..default()
            },
        ))
        .id();
    let button = |label: &str, color| {
        (
            ChildOf(actions),
            Button,
            TabIndex(0),
            Node {
                padding: UiRect::axes(px(14), px(9)),
                ..default()
            },
            BackgroundColor(color),
            children![Text::new(label)],
        )
    };
    commands
        .spawn(button("Cancel", Color::srgb(0.21, 0.25, 0.33)))
        .observe(move |_: On<Activate>, mut commands: Commands| {
            commands.trigger(RequestClose { source: overlay });
        });
    commands
        .spawn(button("Apply", Color::srgb(0.17, 0.35, 0.72)))
        .observe(move |_: On<Activate>, mut commands: Commands| {
            // Даём Bevy применить ввод текущего кадра перед считыванием полей.
            commands
                .delayed()
                .duration(Duration::from_nanos(1))
                .queue(move |world: &mut World| {
                    if world.get::<CreateObj>(overlay).is_none() {
                        return;
                    }
                    let (Some(rgba), Some(size)) = (
                        read_color(world),
                        read_number(world, size).filter(|n| *n > 0.0),
                    ) else {
                        if let Some(mut message) = world.get_mut::<Text>(error) {
                            message.0 = "Enter RGBA in 0-255 and a size greater than 0.".into();
                        }
                        return;
                    };
                    world.despawn(overlay);
                    on_apply(world, rgba, size);
                });
        });
}
