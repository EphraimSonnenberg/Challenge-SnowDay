use bevy::{prelude::*};

use crate::game::{player::player::Player, tiled::tiled::LevelData};

pub struct CameraPlugin;
impl Plugin for CameraPlugin {
    fn build(&self, app: &mut App) {
        app
            .add_systems(Startup, setup)
            .add_systems(Update,update_camera);
    }
}
const PIXEL_RATIO : f32 = 4.0;
#[derive(Component)]
pub struct CameraController;
fn setup(
    mut commands : Commands,
) {
    commands.spawn((
        Camera2d,
        Transform::IDENTITY,
        Projection::from(OrthographicProjection {
            scale: 1.0 / PIXEL_RATIO,
            far: -1000.,
            near: 1000.,
            ..OrthographicProjection::default_2d()
        }),
        CameraController,
    ));
}

fn update_camera(
    mut camera_query : Query<(&CameraController,&mut Transform,&Camera),Without<Player>>,
    player_query : Query<(&Player,&Transform),Without<CameraController>>,
    level_data : Res<LevelData>,
) {
    if let Ok((_camera_controller, mut transform,camera)) = camera_query.single_mut() {

        if let Ok((_player,player_transform)) = player_query.single() {
            transform.translation.x = player_transform.translation.x;
            transform.translation.y = player_transform.translation.y;
        }
        
        if let Some(map) = level_data.map.as_ref() {
            if let Some(size) = camera.physical_viewport_size() {
                let map_width = (map.width * map.tile_width) as f32;
                let map_height = (map.height * map.tile_height) as f32;
                let view_half_size = Vec2::new(size.x as f32, size.y as f32) / (2.0 * PIXEL_RATIO);
                
                if transform.translation.x - view_half_size.x < 0. {
                    transform.translation.x = view_half_size.x;
                }
                if transform.translation.x + view_half_size.x > map_width {
                    transform.translation.x = map_width - view_half_size.x;
                }
                if transform.translation.y + view_half_size.y > map_height {
                    transform.translation.y = map_height - view_half_size.y;
                }
                if transform.translation.y - view_half_size.y < 0. {
                    transform.translation.y = view_half_size.y;
                }
            }
        }
    }
}