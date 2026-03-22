use crate::levels::{MAZE_COLS, MAZE_ROWS, get_maze};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Tile {
    Wall,
    Dot,
    PowerPill,
    Empty,
    GhostDoor,
}

pub struct Maze {
    pub tiles: Vec<Vec<Tile>>,
    pub total_dots: u32,
}

impl Maze {
    pub fn new() -> Self {
        Self::from_level(1)
    }

    pub fn from_level(level: u32) -> Self {
        let layout = get_maze(level);
        let mut tiles = vec![vec![Tile::Empty; MAZE_COLS]; MAZE_ROWS];
        let mut total_dots = 0;

        for (row, line) in layout.iter().enumerate() {
            for (col, ch) in line.chars().enumerate() {
                if col >= MAZE_COLS { break; }
                tiles[row][col] = match ch {
                    'W' => Tile::Wall,
                    '.' => { total_dots += 1; Tile::Dot },
                    'o' => { total_dots += 1; Tile::PowerPill },
                    'G' => Tile::GhostDoor,
                    _   => Tile::Empty,
                };
            }
        }

        Maze { tiles, total_dots }
    }

    pub fn reset(&mut self, level: u32) {
        *self = Maze::from_level(level);
    }

    pub fn tile_at(&self, col: i32, row: i32) -> Tile {
        if row < 0 || row >= MAZE_ROWS as i32 || col < 0 || col >= MAZE_COLS as i32 {
            return Tile::Wall;
        }
        self.tiles[row as usize][col as usize]
    }

    pub fn is_walkable(&self, col: i32, row: i32) -> bool {
        // Pac-Man cannot pass through the ghost door
        matches!(self.tile_at(col, row), Tile::Dot | Tile::PowerPill | Tile::Empty)
    }

    pub fn is_walkable_for_ghost(&self, col: i32, row: i32) -> bool {
        matches!(self.tile_at(col, row), Tile::Dot | Tile::PowerPill | Tile::Empty | Tile::GhostDoor)
    }

    pub fn eat(&mut self, col: usize, row: usize) -> Tile {
        let t = self.tiles[row][col];
        if matches!(t, Tile::Dot | Tile::PowerPill) {
            self.tiles[row][col] = Tile::Empty;
        }
        t
    }

    pub fn remaining_dots(&self) -> u32 {
        self.tiles.iter().flatten()
            .filter(|t| matches!(t, Tile::Dot | Tile::PowerPill))
            .count() as u32
    }
}
