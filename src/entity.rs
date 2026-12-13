use macroquad::prelude::*;

use crate::map::Map;

pub struct Player {
    pub pos: Vec2,
    pub dir: Vec2,
    pub speed: f32,
    pub radius: f32,
    pub is_running: bool,
}

impl Player {
    pub fn new(start: (usize, usize)) -> Self {
        Self {
            pos: vec2(start.0 as f32 + 0.5, start.1 as f32 + 0.5),
            dir: vec2(1.0, 0.0),
            speed: 4.0,
            radius: 0.28,
            is_running: false,
        }
    }

    pub fn noise_radius(&self) -> f32 {
        if self.is_running {
            3.8
        } else {
            0.0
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

        let shift = is_key_down(KeyCode::LeftShift) || is_key_down(KeyCode::RightShift);
        self.is_running = shift && input != Vec2::ZERO;

        if input != Vec2::ZERO {
            let dir = input.normalize();
            self.dir = dir;
            let current_speed = if self.is_running { self.speed * 1.6 } else { self.speed };
            let step = dir * current_speed * dt;

            // sprawdzanie osobno X i Y zeby mozna bylo sie slizgac po scianach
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
    pub base_dir: Vec2,
    pub state: GuardState,
    pub waypoints: Vec<Vec2>,
    pub current_wp: usize,
    pub speed: f32,
    pub wait_timer: f32,
    pub vision_range: f32,
    pub vision_angle: f32, // polowa kata stozka w radianach
    pub suspicion_timer: f32,
}

impl Guard {
    pub fn new(points: Vec<(usize, usize)>) -> Self {
        let mut waypoints = Vec::new();
        for (x, y) in points {
            waypoints.push(vec2(x as f32 + 0.5, y as f32 + 0.5));
        }

        let start = waypoints[0];
        let current_wp = if waypoints.len() > 1 { 1 } else { 0 };
        let dir = if waypoints.len() > 1 {
            (waypoints[1] - start).normalize()
        } else {
            vec2(1.0, 0.0)
        };

        Self {
            pos: start,
            dir,
            base_dir: dir,
            state: GuardState::Patrol,
            waypoints,
            current_wp,
            speed: 2.2,
            wait_timer: 0.0,
            vision_range: 4.5,
            vision_angle: 0.55,
            suspicion_timer: 0.0,
        }
    }

    pub fn can_see_player(&self, player_pos: Vec2, map: &Map) -> bool {
        if self.state == GuardState::KnockedOut {
            return false;
        }

        let to_player = player_pos - self.pos;
        let dist = to_player.length();

        if dist > self.vision_range {
            return false;
        }

        // jak gracz wpadnie prosto na straznika
        if dist < 0.35 {
            return true;
        }

        let dot = self.dir.dot(to_player / dist);
        if dot < self.vision_angle.cos() {
            return false;
        }

        map.has_line_of_sight(self.pos, player_pos)
    }

    pub fn hear_noise(&mut self, noise_pos: Vec2, noise_radius: f32) {
        if self.state == GuardState::KnockedOut || self.state == GuardState::Alert {
            return;
        }

        let to_noise = noise_pos - self.pos;
        if to_noise.length() <= noise_radius {
            self.state = GuardState::Suspicious;
            self.suspicion_timer = 3.0;
            if to_noise.length() > 0.001 {
                self.base_dir = to_noise.normalize();
                self.dir = self.base_dir;
            }
        }
    }

    pub fn update(&mut self, dt: f32) {
        if self.state == GuardState::KnockedOut || self.state == GuardState::Alert {
            return;
        }

        // straznik cos uslyszal - rozglada sie w strone dzwieku
        if self.state == GuardState::Suspicious {
            self.suspicion_timer -= dt;
            let angle = (self.suspicion_timer * 5.0).sin() * 0.5;
            self.dir = rotate_vec(self.base_dir, angle);

            if self.suspicion_timer <= 0.0 {
                self.state = GuardState::Patrol;
            }
            return;
        }

        if self.waypoints.len() < 2 {
            return;
        }

        // pauza na punkcie trasy i rozgladanie sie na boki
        if self.wait_timer > 0.0 {
            self.wait_timer -= dt;
            let angle = (self.wait_timer * 4.5).sin() * 0.65;
            self.dir = rotate_vec(self.base_dir, angle);
            return;
        }

        let target = self.waypoints[self.current_wp];
        let to_target = target - self.pos;
        let dist = to_target.length();
        let step = self.speed * dt;

        if dist <= step {
            self.pos = target;
            self.current_wp = (self.current_wp + 1) % self.waypoints.len();
            self.wait_timer = 1.2;

            let next_target = self.waypoints[self.current_wp];
            let next_dir = next_target - self.pos;
            if next_dir.length() > 0.001 {
                self.base_dir = next_dir.normalize();
                self.dir = self.base_dir;
            }
        } else {
            let dir = to_target / dist;
            self.dir = dir;
            self.base_dir = dir;
            self.pos += dir * step;
        }
    }
}

// obrot wektora 2D o zadany kat w radianach
pub fn rotate_vec(v: Vec2, angle: f32) -> Vec2 {
    let (s, c) = angle.sin_cos();
    vec2(v.x * c - v.y * s, v.x * s + v.y * c)
}