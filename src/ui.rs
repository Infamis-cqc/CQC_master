use macroquad::prelude::*;

use crate::entity::GuardState;
use crate::game::{Game, GameMode};

pub const TILE_SIZE: f32 = 40.0;

pub fn render(game: &Game) {
    clear_background(Color::from_rgba(7, 14, 10, 255));

    let time = get_time() as f32;
    let pulse = (time * 4.0).sin() * 0.5 + 0.5;

    // mapa
    for (y, row) in game.map.tiles.iter().enumerate() {
        for (x, &tile) in row.iter().enumerate() {
            let px = x as f32 * TILE_SIZE;
            let py = y as f32 * TILE_SIZE;

            match tile {
                '#' => {
                    draw_rectangle(px, py, TILE_SIZE, TILE_SIZE, Color::from_rgba(14, 48, 28, 255));
                    draw_rectangle_lines(
                        px + 1.0,
                        py + 1.0,
                        TILE_SIZE - 2.0,
                        TILE_SIZE - 2.0,
                        2.0,
                        Color::from_rgba(40, 210, 100, 255),
                    );
                }
                'X' => {
                    let alpha = (90.0 + pulse * 100.0) as u8;
                    draw_rectangle(
                        px + 2.0,
                        py + 2.0,
                        TILE_SIZE - 4.0,
                        TILE_SIZE - 4.0,
                        Color::from_rgba(240, 200, 40, alpha),
                    );
                    draw_rectangle_lines(
                        px + 2.0,
                        py + 2.0,
                        TILE_SIZE - 4.0,
                        TILE_SIZE - 4.0,
                        2.0,
                        GOLD,
                    );
                    draw_text("EXIT", px + 5.0, py + 25.0, 16.0, BLACK);
                }
                _ => {
                    draw_rectangle_lines(
                        px,
                        py,
                        TILE_SIZE,
                        TILE_SIZE,
                        1.0,
                        Color::from_rgba(20, 50, 30, 120),
                    );
                }
            }
        }
    }

    // straznicy
    for guard in &game.guards {
        for wp in &guard.waypoints {
            draw_circle(
                wp.x * TILE_SIZE,
                wp.y * TILE_SIZE,
                3.0,
                Color::from_rgba(235, 65, 65, 70),
            );
        }

        let gx = guard.pos.x * TILE_SIZE;
        let gy = guard.pos.y * TILE_SIZE;

        let color = match guard.state {
            GuardState::Patrol => Color::from_rgba(235, 65, 65, 255),
            GuardState::Suspicious => YELLOW,
            GuardState::Alert => RED,
            GuardState::KnockedOut => GRAY,
        };

        draw_circle(gx, gy, 14.0, Color::from_rgba(235, 65, 65, 45));
        draw_circle(gx, gy, 10.0, color);

        if guard.state != GuardState::KnockedOut {
            let tip = vec2(gx, gy) + guard.dir * 16.0;
            draw_line(gx, gy, tip.x, tip.y, 3.0, WHITE);
        }
    }

    // gracz
    let cx = game.player.pos.x * TILE_SIZE;
    let cy = game.player.pos.y * TILE_SIZE;

    draw_circle(cx, cy, 15.0 + pulse * 2.0, Color::from_rgba(50, 255, 130, 55));
    draw_circle(cx, cy, 10.0, Color::from_rgba(80, 255, 140, 255));
    let tip = vec2(cx, cy) + game.player.dir * 16.0;
    draw_line(cx, cy, tip.x, tip.y, 3.0, WHITE);

    // dolny pasek HUD
    let hud_y = game.map.height as f32 * TILE_SIZE;
    let hud_w = game.map.width as f32 * TILE_SIZE;
    let hud_h = screen_height() - hud_y;

    draw_rectangle(0.0, hud_y, hud_w, hud_h, Color::from_rgba(5, 10, 7, 255));
    draw_line(0.0, hud_y, hud_w, hud_y, 2.0, Color::from_rgba(40, 210, 100, 255));

    draw_text(
        "[ CODEC 140.85 ]  CQC_MASTER",
        16.0,
        hud_y + 30.0,
        24.0,
        Color::from_rgba(60, 230, 120, 255),
    );

    let status_color = match game.mode {
        GameMode::Victory => GOLD,
        GameMode::GameOver => RED,
        GameMode::Playing => LIGHTGRAY,
    };
    draw_text(game.status, 16.0, hud_y + 62.0, 22.0, status_color);

    draw_text(
        "Controls: [WASD / Arrows] Move   |   [R] Restart   |   [ESC] Quit",
        16.0,
        hud_y + 98.0,
        18.0,
        Color::from_rgba(120, 160, 130, 255),
    );
}