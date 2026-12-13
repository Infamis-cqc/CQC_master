// https://github.com/Infamis-cqc/CQC_master

mod entity;
mod game;
mod map;
mod ui;
mod cqc;
mod levels;

use game::Game;
use image::imageops::FilterType;
use macroquad::miniquad::conf::Icon;
use macroquad::prelude::*;

fn load_icon() -> Option<Icon> {
    let img = image::open("icons/zaskroniec.jpg").ok()?;

    let small: [u8; 16 * 16 * 4] = img
        .resize_exact(16, 16, FilterType::Triangle)
        .to_rgba8()
        .into_raw()
        .try_into()
        .ok()?;

    let medium: [u8; 32 * 32 * 4] = img
        .resize_exact(32, 32, FilterType::Triangle)
        .to_rgba8()
        .into_raw()
        .try_into()
        .ok()?;

    let big: [u8; 64 * 64 * 4] = img
        .resize_exact(64, 64, FilterType::Triangle)
        .to_rgba8()
        .into_raw()
        .try_into()
        .ok()?;

    Some(Icon { small, medium, big })
}

fn window_conf() -> Conf {
    Conf {
        window_title: "CQC_master - Tactical Espionage Action".to_owned(),
        window_width: 960,
        window_height: 520,
        window_resizable: false,
        icon: load_icon(),
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut game = Game::new();

    loop {
        if is_key_pressed(KeyCode::Escape) {
            break;
        }

        game.update(get_frame_time());
        ui::render(&game);

        next_frame().await;
    }
}