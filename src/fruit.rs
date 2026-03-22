use crate::levels::FruitType;
use crate::maze::Maze;
use crate::player::Direction;

const FRUIT_SPEED: f32 = 3.5;

// Waypoints — purely horizontal or vertical segments, all verified open in the maze.
//
// Col 6  is open on every row 1-26 (verified).
// Col 21 is open on every row 1-26 (verified).
// Row 5  is fully open cols 1-26: "W..........................W"
// Row 20 has walls at cols 13-14 so we NEVER cross it horizontally.
//
// The fruit travels a U-shape: down col 6, up col 6, across row 5, down col 21, up col 21, back.
// Expressed as 6 waypoints that loop cleanly with no wall crossings:
//   A(6,5) → B(6,20) : col 6 down
//   B(6,20) → A(6,5) : col 6 up      (reverses — same column)
//   A(6,5) → C(21,5) : row 5 right
//   C(21,5) → D(21,20): col 21 down
//   D(21,20)→ C(21,5) : col 21 up
//   C(21,5) → A(6,5) : row 5 left    → wraps back to A
const WAYPOINTS: &[(i32, i32)] = &[
    ( 6,  5), // A top-left
    ( 6, 20), // B bottom-left  [col 6 down]
    ( 6,  5), // A top-left     [col 6 up]
    (21,  5), // C top-right    [row 5 right — fully open]
    (21, 20), // D bottom-right [col 21 down]
    (21,  5), // C top-right    [col 21 up]
              // wrap → A: row 5 left — fully open
];

pub struct Fruit {
    pub x: f32,
    pub y: f32,
    pub fruit_type: FruitType,
    pub score: u32,
    pub timer: f32,
    pub active: bool,
    pub eaten: bool,
    pub eaten_display_timer: f32,
    pub bob_timer: f32,
    waypoint_idx: usize,
    dir: Direction,
    target_col: i32,
    target_row: i32,
}

impl Fruit {
    pub fn new(fruit_type: FruitType, score: u32) -> Self {
        let start = WAYPOINTS[0];
        Fruit {
            x: start.0 as f32,
            y: start.1 as f32,
            fruit_type,
            score,
            timer: 12.0,
            active: false,
            eaten: false,
            eaten_display_timer: 0.0,
            bob_timer: 0.0,
            waypoint_idx: 0,
            dir: Direction::None,
            target_col: start.0,
            target_row: start.1,
        }
    }

    pub fn spawn(&mut self) {
        let start = WAYPOINTS[0];
        self.x = start.0 as f32;
        self.y = start.1 as f32;
        self.active = true;
        self.eaten = false;
        self.timer = 12.0;
        self.waypoint_idx = 1;
        self.target_col = WAYPOINTS[1].0;
        self.target_row = WAYPOINTS[1].1;
        self.dir = dir_toward(start.0, start.1, WAYPOINTS[1].0, WAYPOINTS[1].1);
    }

    pub fn update(&mut self, dt: f32, _maze: &Maze) {
        self.bob_timer += dt;

        if self.eaten {
            self.eaten_display_timer -= dt;
            if self.eaten_display_timer <= 0.0 {
                self.eaten = false;
                self.active = false;
            }
            return;
        }

        if !self.active { return; }

        self.timer -= dt;
        if self.timer <= 0.0 {
            self.active = false;
            return;
        }

        let speed = FRUIT_SPEED * dt;
        let tx = self.target_col as f32;
        let ty = self.target_row as f32;

        let arrived = (self.x - tx).abs() < speed + 0.05
                   && (self.y - ty).abs() < speed + 0.05;

        if arrived {
            self.x = tx;
            self.y = ty;
            self.waypoint_idx = (self.waypoint_idx + 1) % WAYPOINTS.len();
            let next = WAYPOINTS[self.waypoint_idx];
            self.dir = dir_toward(self.target_col, self.target_row, next.0, next.1);
            self.target_col = next.0;
            self.target_row = next.1;
        } else {
            let (dx, dy) = self.dir.delta();
            self.x += dx * speed;
            self.y += dy * speed;
        }
    }

    pub fn eat(&mut self) -> u32 {
        self.eaten = true;
        self.active = true;
        self.eaten_display_timer = 1.2;
        self.score
    }

    pub fn bob_offset(&self) -> f32 {
        (self.bob_timer * 4.0).sin() * 2.5
    }
}

fn dir_toward(fx: i32, fy: i32, tx: i32, ty: i32) -> Direction {
    let dx = tx - fx;
    let dy = ty - fy;
    if dx.abs() >= dy.abs() {
        if dx > 0 { Direction::Right } else { Direction::Left }
    } else {
        if dy > 0 { Direction::Down } else { Direction::Up }
    }
}
