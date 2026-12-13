use macroquad::prelude::*;

use crate::entity::{rotate_vec, Guard, GuardState};
use crate::game::{Game, GameMode};
use crate::map::Map;

pub const TILE_SIZE: f32 = 40.0;

fn draw_vision_cone(guard: &Guard, map: &Map) {
    if guard.state == GuardState::KnockedOut {
        return;
    }

    let rays = 24;
    let origin = guard.pos * TILE_SIZE;

    let color = match guard.state {
        GuardState::Patrol => Color::from_rgba(240, 210, 70, 48),
        GuardState::Suspicious => Color::from_rgba(255, 190, 30, 85),
        GuardState::Alert => Color::from_rgba(255, 50, 50, 115),
        GuardState::KnockedOut => return,
    };

    let mut prev_pt: Option<Vec2> = None;
    for i in 0..=rays {
        let t = i as f32 / rays as f32;
        let angle = -guard.vision_angle + t * (guard.vision_angle * 2.0);
        let ray_dir = rotate_vec(guard.dir, angle);
        let hit = map.raycast(guard.pos, ray_dir, guard.vision_range) * TILE_SIZE;

        if let Some(prev) = prev_pt {
            draw_triangle(origin, prev, hit, color);
        }
        prev_pt = Some(hit);
    }
}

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

    // stozki widzenia
    for guard in &game.guards {
        draw_vision_cone(guard, &game.map);
    }

    // fale dzwiekowe (pukanie E i CQC slam)
    for wave in &game.noise_waves {
        let progress = wave.timer / wave.duration;
        let r = wave.max_radius * TILE_SIZE * progress;
        let alpha = ((1.0 - progress) * 200.0) as u8;
        draw_circle_lines(
            wave.pos.x * TILE_SIZE,
            wave.pos.y * TILE_SIZE,
            r,
            2.5,
            Color::from_rgba(255, 220, 90, alpha),
        );
    }

    // krag halasu przy bieganiu
    let cx = game.player.pos.x * TILE_SIZE;
    let cy = game.player.pos.y * TILE_SIZE;
    let noise_r = game.player.noise_radius();
    if noise_r > 0.0 {
        let wave = (time * 6.0).fract();
        draw_circle_lines(
            cx,
            cy,
            noise_r * TILE_SIZE * wave,
            2.0,
            Color::from_rgba(100, 255, 160, ((1.0 - wave) * 180.0) as u8),
        );
        draw_circle_lines(
            cx,
            cy,
            noise_r * TILE_SIZE,
            1.0,
            Color::from_rgba(100, 255, 160, 50),
        );
    }

    // straznicy
    for (i, guard) in game.guards.iter().enumerate() {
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

        // podswietlenie celu w zasiegu CQC
        if game.mode == GameMode::Playing && game.cqc_target == Some(i) {
            draw_circle_lines(gx, gy, 18.0, 2.0, SKYBLUE);
            draw_text("[SPACE] CQC", gx - 40.0, gy - 20.0, 16.0, SKYBLUE);
        }

        // ikonki nad straznikiem
        match guard.state {
            GuardState::Suspicious => {
                draw_text("?", gx - 6.0, gy - 18.0, 28.0, YELLOW);
            }
            GuardState::Alert => {
                draw_text("!", gx - 4.0, gy - 18.0, 32.0, RED);
            }
            GuardState::KnockedOut => {
                let offset = (time * 3.0).sin() * 3.0;
                draw_text("ZZZ", gx - 14.0, gy - 16.0 + offset, 16.0, SKYBLUE);
            }
            _ => {}
        }
    }

    // gracz
    draw_circle(cx, cy, 15.0 + pulse * 2.0, Color::from_rgba(50, 255, 130, 55));
    draw_circle(cx, cy, 10.0, Color::from_rgba(80, 255, 140, 255));
    let tip = vec2(cx, cy) + game.player.dir * 16.0;
    draw_line(cx, cy, tip.x, tip.y, 3.0, WHITE);

    // nakladki ekranowe (CQC, Alarm, Sector Clear)
    let hud_y = game.map.height as f32 * TILE_SIZE;
    let hud_w = game.map.width as f32 * TILE_SIZE;

    match game.mode {
        GameMode::GameOver => {
            draw_rectangle(0.0, 0.0, hud_w, hud_y, Color::from_rgba(180, 20, 20, 75));
            draw_text("! ALERT - SPOTTED !", 300.0, hud_y / 2.0, 44.0, RED);
        }
        GameMode::Cqc(_) => {
            draw_rectangle(280.0, 125.0, 400.0, 130.0, Color::from_rgba(8, 18, 12, 235));
            draw_rectangle_lines(280.0, 125.0, 400.0, 130.0, 2.0, SKYBLUE);
            draw_text("CQC ENGAGED", 395.0, 158.0, 28.0, SKYBLUE);
            draw_text("[1] SLAM   - Instant (Loud)", 315.0, 194.0, 22.0, YELLOW);
            draw_text("[2] CHOKE  - Silent Takedown", 315.0, 222.0, 22.0, GREEN);
            draw_text("[SPACE] Release", 315.0, 246.0, 18.0, LIGHTGRAY);
        }
        GameMode::LevelClear => {
            draw_rectangle(240.0, 140.0, 480.0, 100.0, Color::from_rgba(8, 22, 14, 230));
            draw_rectangle_lines(240.0, 140.0, 480.0, 100.0, 2.0, GOLD);
            draw_text("SECTOR CLEAR!", 375.0, 182.0, 34.0, GOLD);
            draw_text("Press [ENTER] to continue", 355.0, 218.0, 22.0, WHITE);
        }
        _ => {}
    }

    // dolny pasek HUD
    let hud_h = screen_height() - hud_y;
    draw_rectangle(0.0, hud_y, hud_w, hud_h, Color::from_rgba(5, 10, 7, 255));
    draw_line(0.0, hud_y, hud_w, hud_y, 2.0, Color::from_rgba(40, 210, 100, 255));

    let header = format!("[ CODEC 140.85 ]  {}", game.current_level_name());
    draw_text(&header, 16.0, hud_y + 30.0, 24.0, Color::from_rgba(60, 230, 120, 255));

    let status_color = match game.mode {
        GameMode::Victory | GameMode::LevelClear => GOLD,
        GameMode::GameOver => RED,
        GameMode::Cqc(_) => SKYBLUE,
        GameMode::Playing => LIGHTGRAY,
    };
    draw_text(game.status, 16.0, hud_y + 62.0, 22.0, status_color);

    draw_text(
        "[WASD] Move | [SHIFT] Run | [SPACE] CQC | [E] Knock | [R] Restart | [ESC] Quit",
        16.0,
        hud_y + 98.0,
        17.0,
        Color::from_rgba(120, 160, 130, 255),
    );
}