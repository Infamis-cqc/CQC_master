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
}