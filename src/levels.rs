// Level definitions - each level is a 28x31 tile map
// W = wall, . = dot, o = power pill, ' ' = empty, G = ghost house door
// All mazes verified: every dot reachable, col 6 & col 21 open on row 8.

pub struct LevelConfig {
    pub ghost_speed_multiplier: f32,
    pub player_speed_multiplier: f32,
    pub frightened_duration: f32,
    pub fruit_type: FruitType,
    pub fruit_score: u32,
    pub wall_color: (f32, f32, f32),
    pub wall_inner: (f32, f32, f32),
}

#[derive(Clone, Copy, Debug)]
pub enum FruitType {
    Cherry,
    Strawberry,
    Orange,
    Apple,
    Melon,
    Galaxian,
    Bell,
    Key,
}

impl FruitType {
    pub fn color(&self) -> (f32, f32, f32) {
        match self {
            FruitType::Cherry     => (0.9, 0.1, 0.1),
            FruitType::Strawberry => (0.9, 0.2, 0.3),
            FruitType::Orange     => (1.0, 0.6, 0.0),
            FruitType::Apple      => (0.2, 0.8, 0.1),
            FruitType::Melon      => (0.3, 0.9, 0.4),
            FruitType::Galaxian   => (0.2, 0.4, 1.0),
            FruitType::Bell       => (1.0, 0.9, 0.0),
            FruitType::Key        => (0.8, 0.8, 0.8),
        }
    }
}

pub fn get_level_config(level: u32) -> LevelConfig {
    match level {
        1 => LevelConfig {
            ghost_speed_multiplier: 0.75, player_speed_multiplier: 0.80,
            frightened_duration: 6.0,
            fruit_type: FruitType::Cherry,     fruit_score: 100,
            wall_color: (0.13, 0.13, 1.00),   wall_inner: (0.00, 0.00, 0.65),
        },
        2 => LevelConfig {
            ghost_speed_multiplier: 0.85, player_speed_multiplier: 0.90,
            frightened_duration: 5.0,
            fruit_type: FruitType::Strawberry, fruit_score: 300,
            wall_color: (0.90, 0.45, 0.00),   wall_inner: (0.60, 0.25, 0.00),
        },
        3 => LevelConfig {
            ghost_speed_multiplier: 0.90, player_speed_multiplier: 0.90,
            frightened_duration: 4.0,
            fruit_type: FruitType::Orange,     fruit_score: 500,
            wall_color: (0.10, 0.75, 0.20),   wall_inner: (0.00, 0.45, 0.08),
        },
        4 => LevelConfig {
            ghost_speed_multiplier: 0.90, player_speed_multiplier: 0.90,
            frightened_duration: 3.0,
            fruit_type: FruitType::Apple,      fruit_score: 700,
            wall_color: (0.90, 0.85, 0.00),   wall_inner: (0.60, 0.55, 0.00),
        },
        5 => LevelConfig {
            ghost_speed_multiplier: 1.00, player_speed_multiplier: 1.00,
            frightened_duration: 2.0,
            fruit_type: FruitType::Melon,      fruit_score: 1000,
            wall_color: (0.85, 0.08, 0.08),   wall_inner: (0.55, 0.00, 0.00),
        },
        6 => LevelConfig {
            ghost_speed_multiplier: 1.00, player_speed_multiplier: 1.00,
            frightened_duration: 2.0,
            fruit_type: FruitType::Galaxian,   fruit_score: 2000,
            wall_color: (0.60, 0.00, 0.90),   wall_inner: (0.35, 0.00, 0.60),
        },
        7 => LevelConfig {
            ghost_speed_multiplier: 1.00, player_speed_multiplier: 1.00,
            frightened_duration: 2.0,
            fruit_type: FruitType::Bell,       fruit_score: 3000,
            wall_color: (0.00, 0.75, 0.85),   wall_inner: (0.00, 0.45, 0.55),
        },
        _ => LevelConfig {
            ghost_speed_multiplier: 1.10, player_speed_multiplier: 1.00,
            frightened_duration: 0.5,
            fruit_type: FruitType::Key,        fruit_score: 5000,
            wall_color: (0.85, 0.85, 0.85),   wall_inner: (0.50, 0.50, 0.50),
        },
    }
}

/// Returns the maze layout for the given level (cycles through 5 designs).
pub fn get_maze(level: u32) -> &'static [&'static str] {
    match ((level - 1) % 5) + 1 {
        1 => MAZE_1,
        2 => MAZE_2,
        3 => MAZE_3,
        4 => MAZE_4,
        _ => MAZE_5,
    }
}

pub const MAZE_COLS: usize = 28;
pub const MAZE_ROWS: usize = 31;

// ── Maze 1 — Classic blue ─────────────────────────────────────────────────────
// 244 dots, 0 dead ends. The original layout.
pub const MAZE_1: &[&str] = &[
    "WWWWWWWWWWWWWWWWWWWWWWWWWWWW",
    "W............WW............W",
    "W.WWWW.WWWWW.WW.WWWWW.WWWW.W",
    "WoWWWW.WWWWW.WW.WWWWW.WWWWoW",
    "W.WWWW.WWWWW.WW.WWWWW.WWWW.W",
    "W..........................W",
    "W.WWWW.WW.WWWWWWWW.WW.WWWW.W",
    "W.WWWW.WW.WWWWWWWW.WW.WWWW.W",
    "W......WW....WW....WW......W",
    "WWWWWW.WWWWW WW WWWWW.WWWWWW",
    "WWWWWW.WWWWW WW WWWWW.WWWWWW",
    "WWWWWW.WW          WW.WWWWWW",
    "WWWWWW.WW WWWGGWWW WW.WWWWWW",
    "WWWWWW.WW W      W WW.WWWWWW",
    "       .  W      W  .       ",
    "WWWWWW.WW W      W WW.WWWWWW",
    "WWWWWW.WW WWWWWWWW WW.WWWWWW",
    "WWWWWW.WW          WW.WWWWWW",
    "WWWWWW.WW WWWWWWWW WW.WWWWWW",
    "WWWWWW.WW WWWWWWWW WW.WWWWWW",
    "W............WW............W",
    "W.WWWW.WWWWW.WW.WWWWW.WWWW.W",
    "W.WWWW.WWWWW.WW.WWWWW.WWWW.W",
    "Wo..WW.......  .......WW..oW",
    "WWW.WW.WW.WWWWWWWW.WW.WW.WWW",
    "WWW.WW.WW.WWWWWWWW.WW.WW.WWW",
    "W......WW....WW....WW......W",
    "W.WWWWWWWWWW.WW.WWWWWWWWWW.W",
    "W.WWWWWWWWWW.WW.WWWWWWWWWW.W",
    "W..........................W",
    "WWWWWWWWWWWWWWWWWWWWWWWWWWWW",
];

// ── Maze 2 — Orange: wider corridors, 4 dead-end pockets ─────────────────────
// Upper section rows 6-8 use narrower wall blocks leaving open pockets.
// Dead ends at (7,7), (7,20), (8,9), (8,18) — risky corners for the player.
pub const MAZE_2: &[&str] = &[
    "WWWWWWWWWWWWWWWWWWWWWWWWWWWW",
    "W............WW............W",
    "W.WWWW.WWWWW.WW.WWWWW.WWWW.W",
    "WoWWWW.WWWWW.WW.WWWWW.WWWWoW",
    "W.WWWW.WWWWW.WW.WWWWW.WWWW.W",
    "W..........................W",
    "W.WW.WW.WW.WWWWWW.WW.WW.WW.W",
    "W.WW.WW.WW.WWWWWW.WW.WW.WW.W",
    "W......WW....WW....WW......W",
    "WWWWWW.WWWWW WW WWWWW.WWWWWW",
    "WWWWWW.WWWWW WW WWWWW.WWWWWW",
    "WWWWWW.WW          WW.WWWWWW",
    "WWWWWW.WW WWWGGWWW WW.WWWWWW",
    "WWWWWW.WW W      W WW.WWWWWW",
    "       .  W      W  .       ",
    "WWWWWW.WW W      W WW.WWWWWW",
    "WWWWWW.WW WWWWWWWW WW.WWWWWW",
    "WWWWWW.WW          WW.WWWWWW",
    "WWWWWW.WW WWWWWWWW WW.WWWWWW",
    "WWWWWW.WW WWWWWWWW WW.WWWWWW",
    "W............WW............W",
    "W.WWWW.WWWWW.WW.WWWWW.WWWW.W",
    "W.WWWW.WWWWW.WW.WWWWW.WWWW.W",
    "Wo..WW.......  .......WW..oW",
    "WWW.WW.WW.WWWWWWWW.WW.WW.WWW",
    "WWW.WW.WW.WWWWWWWW.WW.WW.WWW",
    "W......WW....WW....WW......W",
    "W.WWWWWWWWWW.WW.WWWWWWWWWW.W",
    "W.WWWWWWWWWW.WW.WWWWWWWWWW.W",
    "W..........................W",
    "WWWWWWWWWWWWWWWWWWWWWWWWWWWW",
];

// ── Maze 3 — Green: open upper section, 6 dead ends ──────────────────────────
// Rows 2-4 use long wall blocks creating a different upper topology.
// Row 3 centre is walled off (cols 11-16) so no isolated dots.
// Dead ends at (8,9), (8,18) and corners of the open upper section.
pub const MAZE_3: &[&str] = &[
    "WWWWWWWWWWWWWWWWWWWWWWWWWWWW",
    "W............WW............W",
    "W.WWWWWWWWWW.WW.WWWWWWWWWW.W",
    "Wo.........WWWWWW.........oW",
    "W.WWWWWWWWWW.WW.WWWWWWWWWW.W",
    "W..........................W",
    "W.WWWW.WW.WWWWWWWW.WW.WWWW.W",
    "W......WW..........WW......W",
    "W......WW....WW....WW......W",
    "WWWWWW.WWWWW WW WWWWW.WWWWWW",
    "WWWWWW.WWWWW WW WWWWW.WWWWWW",
    "WWWWWW.WW          WW.WWWWWW",
    "WWWWWW.WW WWWGGWWW WW.WWWWWW",
    "WWWWWW.WW W      W WW.WWWWWW",
    "       .  W      W  .       ",
    "WWWWWW.WW W      W WW.WWWWWW",
    "WWWWWW.WW WWWWWWWW WW.WWWWWW",
    "WWWWWW.WW          WW.WWWWWW",
    "WWWWWW.WW WWWWWWWW WW.WWWWWW",
    "WWWWWW.WW WWWWWWWW WW.WWWWWW",
    "W............WW............W",
    "W.WWWW.WWWWW.WW.WWWWW.WWWW.W",
    "W.WWWW.WWWWW.WW.WWWWW.WWWW.W",
    "Wo..WW.......  .......WW..oW",
    "WWW.WW.WW.WWWWWWWW.WW.WW.WWW",
    "WWW.WW.WW.WWWWWWWW.WW.WW.WWW",
    "W......WW....WW....WW......W",
    "W.WWWWWWWWWW.WW.WWWWWWWWWW.W",
    "W.WWWWWWWWWW.WW.WWWWWWWWWW.W",
    "W..........................W",
    "WWWWWWWWWWWWWWWWWWWWWWWWWWWW",
];

// ── Maze 4 — Yellow: zigzag upper, 2 dead ends ───────────────────────────────
// Rows 6-7 create a zigzag pattern with dead-end pockets at (7,7) and (8,18).
pub const MAZE_4: &[&str] = &[
    "WWWWWWWWWWWWWWWWWWWWWWWWWWWW",
    "W............WW............W",
    "W.WWWW.WWWWW.WW.WWWWW.WWWW.W",
    "WoWWWW.WWWWW.WW.WWWWW.WWWWoW",
    "W.WWWW.WWWWW.WW.WWWWW.WWWW.W",
    "W..........................W",
    "W.WWWWWWW.WW.WWWW.WW.WWWWW.W",
    "W.......W.WW.WWWW.WW.......W",
    "W......WW....WW....WW......W",
    "WWWWWW.WWWWW WW WWWWW.WWWWWW",
    "WWWWWW.WWWWW WW WWWWW.WWWWWW",
    "WWWWWW.WW          WW.WWWWWW",
    "WWWWWW.WW WWWGGWWW WW.WWWWWW",
    "WWWWWW.WW W      W WW.WWWWWW",
    "       .  W      W  .       ",
    "WWWWWW.WW W      W WW.WWWWWW",
    "WWWWWW.WW WWWWWWWW WW.WWWWWW",
    "WWWWWW.WW          WW.WWWWWW",
    "WWWWWW.WW WWWWWWWW WW.WWWWWW",
    "WWWWWW.WW WWWWWWWW WW.WWWWWW",
    "W............WW............W",
    "W.WWWW.WWWWW.WW.WWWWW.WWWW.W",
    "W.WWWW.WWWWW.WW.WWWWW.WWWW.W",
    "Wo..WW.......  .......WW..oW",
    "WWW.WW.WW.WWWWWWWW.WW.WW.WWW",
    "WWW.WW.WW.WWWWWWWW.WW.WW.WWW",
    "W......WW....WW....WW......W",
    "W.WWWWWWWWWW.WW.WWWWWWWWWW.W",
    "W.WWWWWWWWWW.WW.WWWWWWWWWW.W",
    "W..........................W",
    "WWWWWWWWWWWWWWWWWWWWWWWWWWWW",
];

// ── Maze 5 — Red: hardest, extra power pills, asymmetric lower section ────────
// Row 21 uses long wall blocks creating dead-end pockets in the lower section.
// Row 22 is asymmetric — dead end at col 27 side.
// Row 26 has extra power pills for risk/reward.
pub const MAZE_5: &[&str] = &[
    "WWWWWWWWWWWWWWWWWWWWWWWWWWWW",
    "W............WW............W",
    "W.WWWW.WWWWW.WW.WWWWW.WWWW.W",
    "WoWWWW.WWWWW.WW.WWWWW.WWWWoW",
    "W.WWWW.WWWWW.WW.WWWWW.WWWW.W",
    "W..........................W",
    "W.WWWW.WW.WWWWWWWW.WW.WWWW.W",
    "W.WWWW.WW.WWWWWWWW.WW.WWWW.W",
    "W......WW....WW....WW......W",
    "WWWWWW.WWWWW WW WWWWW.WWWWWW",
    "WWWWWW.WWWWW WW WWWWW.WWWWWW",
    "WWWWWW.WW          WW.WWWWWW",
    "WWWWWW.WW WWWGGWWW WW.WWWWWW",
    "WWWWWW.WW W      W WW.WWWWWW",
    "       .  W      W  .       ",
    "WWWWWW.WW W      W WW.WWWWWW",
    "WWWWWW.WW WWWWWWWW WW.WWWWWW",
    "WWWWWW.WW          WW.WWWWWW",
    "WWWWWW.WW WWWWWWWW WW.WWWWWW",
    "WWWWWW.WW WWWWWWWW WW.WWWWWW",
    "W............WW............W",
    "W.WWWWWWWWWW.WW.WWWWWWWWWW.W",
    "W...........WW..WW.........W",
    "Wo..WW.......  .......WW..oW",
    "WWW.WW.WW.WWWWWWWW.WW.WW.WWW",
    "WWW.WW.WW.WWWWWWWW.WW.WW.WWW",
    "Wo.....WW....WW....WW.....oW",
    "W.WWWWWWWWWW.WW.WWWWWWWWWW.W",
    "W.WWWWWWWWWW.WW.WWWWWWWWWW.W",
    "W..........................W",
    "WWWWWWWWWWWWWWWWWWWWWWWWWWWW",
];
