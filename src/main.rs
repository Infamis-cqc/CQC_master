//! CQC_master - gra 2D typu stealth inspirowana serią Metal Gear Solid.
//! Repozytorium projektu: https://github.com/Infamis-cqc/CQC_master

mod map;
mod ui;

use macroquad::prelude::*;
use map::Map;

fn window_conf() -> Conf {
    Conf {
        window_title: "CQC_master - Tactical Espionage Action".to_owned(),
        window_width: 960,
        window_height: 520,
        window_resizable: false,
        ..Default::default()
    }
}

fn can_move_to(map: &Map, x: f32, y: f32, radius: f32) -> bool {
    let corners = [
        (x - radius, y - radius),
        (x + radius, y - radius),
        (x - radius, y + radius),
        (x + radius, y + radius),
    ];

    for (cx, cy) in corners {
        if cx < 0.0 || cy < 0.0 {
            return false;
        }
        if !map.is_walkable(cx as usize, cy as usize) {
            return false;
        }
    }
    true
}

#[macroquad::main(window_conf)]
async fn main() {
    let map = Map::new();
    let start_pos = vec2(
        map.player_start.0 as f32 + 0.5,
        map.player_start.1 as f32 + 0.5,
    );

    let mut player_pos = start_pos;
    let mut player_dir = vec2(1.0, 0.0);
    let mut mission_complete = false;
    let mut status = "STATUS: Infiltration active. Reach the extraction zone (EXIT).";

    let player_speed = 4.5;
    let player_radius = 0.28;

    loop {
        if is_key_pressed(KeyCode::Escape) {
            break;
        }

        if is_key_pressed(KeyCode::R) {
            player_pos = start_pos;
            player_dir = vec2(1.0, 0.0);
            mission_complete = false;
            status = "STATUS: Position reset. Stay unseen.";
        }

        if !mission_complete {
            let dt = get_frame_time();
            let mut input = Vec2::ZERO;

            if is_key_down(KeyCode::W) || is_key_down(KeyCode::Up) {
                input.y -= 1.0;
            }
            if is_key_down(KeyCode::S) || is_key_down(KeyCode::Down) {
                input.y += 1.0;
            }
            if is_key_down(KeyCode::A) || is_key_down(KeyCode::Left) {
                input.x -= 1.0;
            }
            if is_key_down(KeyCode::D) || is_key_down(KeyCode::Right) {
                input.x += 1.0;
            }

            if input != Vec2::ZERO {
                let dir = input.normalize();
                player_dir = dir;
                let step = dir * player_speed * dt;

                if can_move_to(&map, player_pos.x + step.x, player_pos.y, player_radius) {
                    player_pos.x += step.x;
                }
                if can_move_to(&map, player_pos.x, player_pos.y + step.y, player_radius) {
                    player_pos.y += step.y;
                }

                if map.is_exit(player_pos.x as usize, player_pos.y as usize) {
                    mission_complete = true;
                    status = "MISSION ACCOMPLISHED! Press [R] to replay or [ESC] to quit.";
                }
            }
        }

        ui::render(&map, player_pos, player_dir, status, mission_complete);
        next_frame().await;
    }
}