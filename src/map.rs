use macroquad::prelude::*;

pub struct Map {
    pub width: usize,
    pub height: usize,
    pub tiles: Vec<Vec<char>>,
    pub player_start: (usize, usize),
}

impl Map {
    pub fn new() -> Self {
        let raw_map = [
            "########################",
            "#@......#..............#",
            "#.####..#..####..####..#",
            "#.#........#........#..#",
            "#.#..####..#..####..#..#",
            "#....#........#........#",
            "###..#..####..#..####..#",
            "#.......#..............#",
            "#..####.#..####..####.X#",
            "########################",
        ];

        let mut player_start = (1, 1);
        let mut tiles: Vec<Vec<char>> = Vec::new();

        for (y, row) in raw_map.iter().enumerate() {
            let mut row_chars: Vec<char> = Vec::new();
            for (x, ch) in row.chars().enumerate() {
                if ch == '@' {
                    player_start = (x, y);
                    row_chars.push('.');
                } else {
                    row_chars.push(ch);
                }
            }
            tiles.push(row_chars);
        }

        let height = tiles.len();
        let width = tiles[0].len();

        Self {
            width,
            height,
            tiles,
            player_start,
        }
    }

    pub fn is_walkable(&self, x: usize, y: usize) -> bool {
        if y >= self.height || x >= self.width {
            return false;
        }
        self.tiles[y][x] != '#'
    }

    pub fn is_exit(&self, x: usize, y: usize) -> bool {
        if y >= self.height || x >= self.width {
            return false;
        }
        self.tiles[y][x] == 'X'
    }

    // rzuca promien od origin w kierunku dir az trafi w sciane albo max_dist
    pub fn raycast(&self, origin: Vec2, dir: Vec2, max_dist: f32) -> Vec2 {
        let step = 0.05;
        let mut dist = 0.0;

        while dist < max_dist {
            dist += step;
            let p = origin + dir * dist;
            if p.x < 0.0 || p.y < 0.0 || !self.is_walkable(p.x as usize, p.y as usize) {
                return origin + dir * (dist - step);
            }
        }

        origin + dir * max_dist
    }

    // sprawdza czy miedzy dwoma punktami nie ma sciany
    pub fn has_line_of_sight(&self, from: Vec2, to: Vec2) -> bool {
        let diff = to - from;
        let dist = diff.length();
        if dist < 0.001 {
            return true;
        }

        let dir = diff / dist;
        let step = 0.05;
        let mut d = step;

        while d < dist {
            let p = from + dir * d;
            if p.x < 0.0 || p.y < 0.0 || !self.is_walkable(p.x as usize, p.y as usize) {
                return false;
            }
            d += step;
        }

        true
    }
}