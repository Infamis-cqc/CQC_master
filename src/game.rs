use macroquad::prelude::*;

use crate::entity::{Guard, GuardState, Player};
use crate::map::Map;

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

        if self.mode != GameMode::Playing {
            return;
        }

        self.player.update(dt, &self.map);
        let noise_r = self.player.noise_radius();
        let mut any_suspicious = false;

        for guard in &mut self.guards {
            if noise_r > 0.0 {
                guard.hear_noise(self.player.pos, noise_r);
            }

            guard.update(dt);

            if guard.can_see_player(self.player.pos, &self.map) {
                guard.state = GuardState::Alert;
                self.mode = GameMode::GameOver;
                self.status = "ALERT! You were spotted! Press [R] to retry.";
                return;
            }

            if guard.state == GuardState::Suspicious {
                any_suspicious = true;
            }
        }

        let px = self.player.pos.x as usize;
        let py = self.player.pos.y as usize;
        if self.map.is_exit(px, py) {
            self.mode = GameMode::Victory;
            self.status = "MISSION ACCOMPLISHED! Press [R] to replay or [ESC] to quit.";
        } else if any_suspicious {
            self.status = "CAUTION: Guard heard your footsteps!";
        } else {
            self.status = "STATUS: Infiltration active. Reach EXIT.";
        }
    }
}

fn spawn_guards() -> Vec<Guard> {
    vec![
        // petla wokol prawego sektora przy wyjsciu
        Guard::new(vec![(15, 5), (22, 5), (22, 7), (15, 7)]),
        // patrol w srodku mapy
        Guard::new(vec![(3, 3), (10, 3), (10, 5), (6, 5), (10, 5), (10, 3)]),
        // patrol na dolnym lewym korytarzu
        Guard::new(vec![(1, 7), (7, 7)]),
    ]
}