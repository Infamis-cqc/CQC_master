use macroquad::prelude::*;

use crate::entity::{Guard, GuardState};

pub const CQC_RANGE: f32 = 1.25;
pub const SLAM_NOISE: f32 = 5.0;
pub const KNOCK_NOISE: f32 = 5.5;

pub struct NoiseWave {
    pub pos: Vec2,
    pub max_radius: f32,
    pub timer: f32,
    pub duration: f32,
}

impl NoiseWave {
    pub fn new(pos: Vec2, max_radius: f32) -> Self {
        Self {
            pos,
            max_radius,
            timer: 0.0,
            duration: 0.65,
        }
    }

    pub fn update(&mut self, dt: f32) -> bool {
        self.timer += dt;
        self.timer < self.duration
    }
}

// szuka najblizszego aktywnego straznika w zasiegu CQC
pub fn find_cqc_target(player_pos: Vec2, guards: &[Guard]) -> Option<usize> {
    let mut best_idx = None;
    let mut best_dist = CQC_RANGE;

    for (i, guard) in guards.iter().enumerate() {
        if guard.state == GuardState::KnockedOut {
            continue;
        }
        let dist = (guard.pos - player_pos).length();
        if dist <= best_dist {
            best_dist = dist;
            best_idx = Some(i);
        }
    }

    best_idx
}