use bevy::prelude::*;

use crate::game::game::GamePlugin;
pub mod game;
fn main() {
    App::new()
        .add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: String::from("Bevy Platformer"),
                        ..Default::default()
                    }),
                    ..default()
                })
                .set(ImagePlugin::default_nearest()),
        )
        .insert_resource(ClearColor(Color::srgb(0.4, 0.35, 0.45)))
        .add_plugins(GamePlugin)
        .run();
}