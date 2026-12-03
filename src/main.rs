// https://github.com/Infamis-cqc/CQC_master

mod entity;
mod game;
mod map;
mod ui;

use game::Game;
use macroquad::prelude::*;

fn window_conf() -> Conf {
    Conf {
        window_title: "CQC_master - Tactical Espionage Action".to_owned(),
        window_width: 960,
        window_height: 520,
        window_resizable: false,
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