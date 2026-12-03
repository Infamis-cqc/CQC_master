use macroquad::prelude::*;

use crate::map::Map;

pub struct Player {
    pub pos: Vec2,
    pub dir: Vec2,
    pub speed: f32,
    pub radius: f32,
}

impl Player {
    pub fn new(start: (usize, usize)) -> Self {
        Self {
            pos: vec2(start.0 as f32 + 0.5, start.1 as f32 + 0.5),
            dir: vec2(1.0, 0.0),
            speed: 4.5,
            radius: 0.28,
        }
    }

    pub fn update(&mut self, dt: f32, map: &Map) {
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
            self.dir = dir;
            let step = dir * self.speed * dt;

            if can_move_to(map, self.pos.x + step.x, self.pos.y, self.radius) {
                self.pos.x += step.x;
            }
            if can_move_to(map, self.pos.x, self.pos.y + step.y, self.radius) {
                self.pos.y += step.y;
            }
        }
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

#[allow(dead_code)]
#[derive(PartialEq)]
pub enum GuardState {
    Patrol,
    Suspicious,
    Alert,
    KnockedOut,
}

pub struct Guard {
    pub pos: Vec2,
    pub dir: Vec2,
    pub state: GuardState,
}

impl Guard {
    pub fn new(x: usize, y: usize, dir: Vec2) -> Self {
        Self {
            pos: vec2(x as f32 + 0.5, y as f32 + 0.5),
            dir: dir.normalize(),
            state: GuardState::Patrol,
        }
    }
}