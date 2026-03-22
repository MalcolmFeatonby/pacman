use crate::maze::Maze;
use crate::levels::MAZE_COLS;

pub const BASE_SPEED: f32 = 7.5; // tiles per second

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Direction {
    Up, Down, Left, Right, None,
}

impl Direction {
    pub fn delta(&self) -> (f32, f32) {
        match self {
            Direction::Up    => ( 0.0, -1.0),
            Direction::Down  => ( 0.0,  1.0),
            Direction::Left  => (-1.0,  0.0),
            Direction::Right => ( 1.0,  0.0),
            Direction::None  => ( 0.0,  0.0),
        }
    }
    pub fn opposite(&self) -> Direction {
        match self {
            Direction::Up    => Direction::Down,
            Direction::Down  => Direction::Up,
            Direction::Left  => Direction::Right,
            Direction::Right => Direction::Left,
            Direction::None  => Direction::None,
        }
    }
    pub fn is_horizontal(&self) -> bool {
        matches!(self, Direction::Left | Direction::Right)
    }
}

pub struct Player {
    pub x: f32,
    pub y: f32,
    pub dir: Direction,
    pub next_dir: Direction,
    pub speed_mult: f32,
    pub mouth_angle: f32,
    pub mouth_open: bool,
    pub alive: bool,
}

impl Player {
    pub fn new() -> Self {
        Player {
            x: 14.0,
            y: 23.0,
            dir: Direction::None,
            next_dir: Direction::None,
            speed_mult: 1.0,
            mouth_angle: 0.3,
            mouth_open: true,
            alive: true,
        }
    }

    pub fn reset(&mut self) {
        self.x = 14.0;
        self.y = 23.0;
        self.dir = Direction::None;
        self.next_dir = Direction::None;
        self.alive = true;
    }

    pub fn update(&mut self, dt: f32, maze: &Maze) {
        if !self.alive { return; }

        let speed = BASE_SPEED * self.speed_mult * dt;

        // Snap the axis we're NOT moving on to the nearest integer (keeps us in lane)
        match self.dir {
            Direction::Left | Direction::Right => {
                self.y = snap_to_grid(self.y, speed);
            }
            Direction::Up | Direction::Down => {
                self.x = snap_to_grid(self.x, speed);
            }
            Direction::None => {}
        }

        // Try to honour a buffered turn when we reach a tile centre
        if self.next_dir != self.dir && self.next_dir != Direction::None {
            // We can turn immediately if it's the opposite direction
            // or if we're close enough to a tile centre on the perpendicular axis
            let can_turn = if self.next_dir == self.dir.opposite() {
                true
            } else {
                at_tile_centre(self.x, self.y, self.dir, speed)
            };

            if can_turn {
                let (nx, ny) = next_tile(self.x, self.y, self.next_dir);
                if maze.is_walkable(nx, ny) {
                    // Snap to centre before turning
                    self.x = self.x.round();
                    self.y = self.y.round();
                    self.dir = self.next_dir;
                }
            }
        }

        // Move in current direction if the next tile is open
        if self.dir != Direction::None {
            let (nx, ny) = next_tile(self.x, self.y, self.dir);
            let in_tunnel = is_tunnel_exit(nx, ny);
            if maze.is_walkable(nx, ny) || in_tunnel {
                let (dx, dy) = self.dir.delta();
                self.x += dx * speed;
                self.y += dy * speed;
            } else {
                // Snap to tile centre so we sit flush against the wall
                self.x = self.x.round();
                self.y = self.y.round();
            }
        }

        // Tunnel wrap — once Pac-Man exits either side, pop out the other
        if self.x < -0.5 { self.x = MAZE_COLS as f32 - 0.5; }
        if self.x > MAZE_COLS as f32 - 0.5 { self.x = -0.5; }

        // Animate mouth
        let mouth_speed = 6.0;
        if self.mouth_open {
            self.mouth_angle += mouth_speed * dt;
            if self.mouth_angle >= 0.45 { self.mouth_open = false; }
        } else {
            self.mouth_angle -= mouth_speed * dt;
            if self.mouth_angle <= 0.02 { self.mouth_open = true; }
        }
    }

    pub fn tile_col(&self) -> usize { self.x.round().max(0.0) as usize }
    pub fn tile_row(&self) -> usize { self.y.round().max(0.0) as usize }
}

/// Snap a coordinate to the nearest integer if we're within `speed` of it.
fn snap_to_grid(v: f32, speed: f32) -> f32 {
    let rounded = v.round();
    if (v - rounded).abs() <= speed { rounded } else { v }
}

/// Are we close enough to a tile centre to make a perpendicular turn?
fn at_tile_centre(x: f32, y: f32, dir: Direction, speed: f32) -> bool {
    let threshold = speed + 0.15;
    match dir {
        Direction::Left | Direction::Right => (y - y.round()).abs() < threshold,
        Direction::Up   | Direction::Down  => (x - x.round()).abs() < threshold,
        Direction::None => true,
    }
}

/// Return the tile coordinates of the cell we'd enter next in `dir`.
pub fn next_tile(x: f32, y: f32, dir: Direction) -> (i32, i32) {
    let col = x.round() as i32;
    let row = y.round() as i32;
    let (dx, dy) = dir.delta();
    (col + dx as i32, row + dy as i32)
}

/// True when the next tile is off the left/right edge on the tunnel row (row 14).
fn is_tunnel_exit(col: i32, row: i32) -> bool {
    row == 14 && (col < 0 || col >= MAZE_COLS as i32)
}
