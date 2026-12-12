use bevy::prelude::*;
use bevy_ecs_tilemap::TilemapPlugin;

use crate::game::{animation::animation::AtlasAnimationPlugin, camera::camera::CameraPlugin, level::level::LevelPlugin, player::player::PlayerPlugin, tiled::tiled::TiledMapPlugin};

pub struct GamePlugin;
impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(LevelPlugin)
            .add_plugins((
                PlayerPlugin,
                AtlasAnimationPlugin,
                CameraPlugin,
                TilemapPlugin,
                TiledMapPlugin
            ));
    }
}