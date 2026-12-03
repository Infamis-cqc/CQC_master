use macroquad::prelude::*;

use crate::entity::{Guard, Player};
use crate::map::Map;

#[allow(dead_code)]
#[derive(PartialEq)]
pub enum GameMode {
    Playing,
    Victory,
    GameOver,
}

pub struct Game {
    pub map: Map,
    pub player: Player,
    pub guards: Vec<Guard>,
    pub mode: GameMode,
    pub status: &'static str,
}

impl Game {
    pub fn new() -> Self {
        let map = Map::new();
        let player = Player::new(map.player_start);
        let guards = spawn_guards();

        Self {
            map,
            player,
            guards,
            mode: GameMode::Playing,
            status: "STATUS: Infiltration active. Reach EXIT.",
        }
    }

    pub fn reset(&mut self) {
        self.player = Player::new(self.map.player_start);
        self.guards = spawn_guards();
        self.mode = GameMode::Playing;
        self.status = "STATUS: Position reset. Stay unseen.";
    }

    pub fn update(&mut self, dt: f32) {
        if is_key_pressed(KeyCode::R) {
            self.reset();
            return;
        }

        if self.mode == GameMode::Playing {
            self.player.update(dt, &self.map);

            let px = self.player.pos.x as usize;
            let py = self.player.pos.y as usize;
            if self.map.is_exit(px, py) {
                self.mode = GameMode::Victory;
                self.status = "MISSION ACCOMPLISHED! Press [R] to replay or [ESC] to quit.";
            }
        }
    }
}

fn spawn_guards() -> Vec<Guard> {
    vec![
        Guard::new(10, 5, vec2(-1.0, 0.0)),
        Guard::new(15, 7, vec2(0.0, 1.0)),
    ]
}