use bevy::prelude::*;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_systems(Startup, setup)
        .run();
}

fn setup(mut commands: Commands) {
   
    commands.spawn(Camera2d);


    commands.spawn((
        Sprite::from_color(Color::srgb(0.2, 0.7, 0.9), Vec2::splat(120.0)),
        Transform::from_xyz(0.0, 20.0, 0.0),
    ));

    
    commands.spawn((
        Text::new("Hello Bevy"),
        TextFont::from_font_size(36.0),
        TextColor(Color::WHITE),
        Node {
            position_type: PositionType::Absolute,
            bottom: Val::Px(80.0),
            left: Val::Percent(50.0),
            ..default()
        },
    ));
}
