use macroquad::prelude::*;

use crate::cqc::{find_cqc_target, NoiseWave, KNOCK_NOISE, SLAM_NOISE};
use crate::entity::{Guard, GuardState, Player};
use crate::levels::{get_levels, LevelData};
use crate::map::Map;

#[derive(PartialEq)]
pub enum GameMode {
    Playing,
    Cqc(usize),
    LevelClear,
    Victory,
    GameOver,
}

pub struct Game {
    pub levels: Vec<LevelData>,
    pub level_idx: usize,
    pub map: Map,
    pub player: Player,
    pub guards: Vec<Guard>,
    pub noise_waves: Vec<NoiseWave>,
    pub cqc_target: Option<usize>,
    pub mode: GameMode,
    pub status: &'static str,
}

impl Game {
    pub fn new() -> Self {
        let levels = get_levels();
        let map = Map::from_raw(&levels[0].raw_map);
        let player = Player::new(map.player_start);
        let guards = spawn_guards(&levels[0]);

        Self {
            levels,
            level_idx: 0,
            map,
            player,
            guards,
            noise_waves: Vec::new(),
            cqc_target: None,
            mode: GameMode::Playing,
            status: "STATUS: Infiltration active. Reach EXIT.",
        }
    }

    pub fn current_level_name(&self) -> &'static str {
        self.levels[self.level_idx].name
    }

    pub fn load_level(&mut self, idx: usize) {
        self.level_idx = idx;
        self.map = Map::from_raw(&self.levels[idx].raw_map);
        self.player = Player::new(self.map.player_start);
        self.guards = spawn_guards(&self.levels[idx]);
        self.noise_waves.clear();
        self.cqc_target = None;
        self.mode = GameMode::Playing;
        self.status = "STATUS: Infiltration active. Reach EXIT.";
    }

    pub fn reset(&mut self) {
        let idx = if self.mode == GameMode::Victory {
            0
        } else {
            self.level_idx
        };
        self.load_level(idx);
        self.status = "STATUS: Position reset. Stay unseen.";
    }

    fn emit_noise(&mut self, pos: Vec2, radius: f32) {
        self.noise_waves.push(NoiseWave::new(pos, radius));
        for guard in &mut self.guards {
            guard.hear_noise(pos, radius);
        }
    }

    pub fn update(&mut self, dt: f32) {
        if is_key_pressed(KeyCode::R) {
            self.reset();
            return;
        }

        // aktualizacja fal dzwiekowych
        self.noise_waves.retain_mut(|w| w.update(dt));

        match self.mode {
            GameMode::LevelClear => {
                if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) {
                    let next = self.level_idx + 1;
                    self.load_level(next);
                }
                return;
            }
            GameMode::Cqc(idx) => {
                if is_key_pressed(KeyCode::Key1) {
                    // Slam - szybki ale glosny
                    let pos = self.guards[idx].pos;
                    self.guards[idx].state = GuardState::KnockedOut;
                    self.mode = GameMode::Playing;
                    self.emit_noise(pos, SLAM_NOISE);
                    self.status = "CQC SLAM! Guard knocked out (loud).";
                } else if is_key_pressed(KeyCode::Key2) {
                    // Choke - ciche obezwladnienie
                    self.guards[idx].state = GuardState::KnockedOut;
                    self.mode = GameMode::Playing;
                    self.status = "CQC CHOKE! Guard neutralized silently.";
                } else if is_key_pressed(KeyCode::Space) {
                    self.mode = GameMode::Playing;
                    self.status = "CQC released.";
                }
                return;
            }
            GameMode::Victory | GameMode::GameOver => return,
            GameMode::Playing => {}
        }

        self.player.update(dt, &self.map);

        // wabik / pukanie pod E
        if is_key_pressed(KeyCode::E) {
            let pos = self.player.pos;
            self.emit_noise(pos, KNOCK_NOISE);
            self.status = "DECOY: Knocked on the floor to lure guards.";
        }

        // sprawdzanie celu do CQC
        self.cqc_target = find_cqc_target(self.player.pos, &self.guards);
        if is_key_pressed(KeyCode::Space) {
            if let Some(idx) = self.cqc_target {
                self.mode = GameMode::Cqc(idx);
                self.status = "CQC HOLD! [1] Slam (Loud)  |  [2] Choke (Silent)  |  [SPACE] Release";
                return;
            }
        }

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
            if self.level_idx + 1 < self.levels.len() {
                self.mode = GameMode::LevelClear;
                self.status = "SECTOR CLEAR! Press [ENTER] for next sector.";
            } else {
                self.mode = GameMode::Victory;
                self.status = "MISSION ACCOMPLISHED! All sectors clear. [R] Replay / [ESC] Quit";
            }
        } else if any_suspicious {
            self.status = "CAUTION: Guard heard a noise!";
        }
    }
}

fn spawn_guards(level: &LevelData) -> Vec<Guard> {
    let mut guards = Vec::new();
    for route in &level.guard_routes {
        guards.push(Guard::new(route.clone()));
    }
    guards
}