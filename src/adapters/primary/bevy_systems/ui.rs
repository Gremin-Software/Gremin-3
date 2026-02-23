use crate::application::GameLoopState;
use bevy::prelude::*;

use super::GameLoopResource;

#[derive(Component)]
pub struct GameOverText;

#[derive(Component)]
pub struct LivesText;

#[derive(Resource)]
pub struct UiAssets {
    font: Handle<Font>,
}

pub fn setup_ui(mut commands: Commands, asset_server: Res<AssetServer>) {
    let font: Handle<Font> = asset_server.load("fonts/FiraSans-Bold.ttf");

    commands.insert_resource(UiAssets { font: font.clone() });

    commands.spawn((
        Text::new("Lives: 5"),
        TextFont {
            font: font.clone(),
            font_size: 30.0,
            ..default()
        },
        TextColor(Color::srgb(1.0, 1.0, 1.0)),
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(10.0),
            left: Val::Px(10.0),
            ..default()
        },
        LivesText,
    ));

    commands.spawn((
        Text::new("GAME OVER\nPress R to restart"),
        TextFont {
            font,
            font_size: 50.0,
            ..default()
        },
        TextColor(Color::srgb(1.0, 0.2, 0.2)),
        TextLayout::new_with_justify(JustifyText::Center),
        Node {
            position_type: PositionType::Absolute,
            top: Val::Percent(40.0),
            left: Val::Percent(25.0),
            width: Val::Percent(50.0),
            ..default()
        },
        Visibility::Hidden,
        GameOverText,
    ));
}

pub fn update_ui(
    game_loop: Res<GameLoopResource>,
    mut game_over_query: Query<&mut Visibility, With<GameOverText>>,
    mut lives_query: Query<&mut Text, (With<LivesText>, Without<GameOverText>)>,
) {
    for mut visibility in game_over_query.iter_mut() {
        *visibility = if game_loop.0.state == GameLoopState::GameOver {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }

    for mut text in lives_query.iter_mut() {
        **text = format!("Lives: {}", game_loop.0.player.lives);
    }
}
