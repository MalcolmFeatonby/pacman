use crate::maze::Maze;
use crate::player::{Direction, Player};
use crate::levels::MAZE_COLS;
use rand::Rng;

pub const GHOST_BASE_SPEED: f32 = 6.5;

// Ghost house door is at row 12, cols 13-14.
// Ghosts exit by moving to col 14, row 11 (just above the door).
const EXIT_COL: i32 = 14;
const EXIT_ROW: i32 = 11;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum GhostMode {
    Chase,
    Scatter,
    Frightened,
    Eaten,
    /// Bouncing inside the house waiting to leave
    House,
    /// Actively navigating out through the door
    Exiting,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum GhostType {
    Blinky,
    Pinky,
    Inky,
    Clyde,
}

#[derive(Clone)]
pub struct Ghost {
    pub ghost_type: GhostType,
    pub x: f32,
    pub y: f32,
    pub dir: Direction,
    pub mode: GhostMode,
    pub frightened_timer: f32,
    pub flash_timer: f32,
    pub flashing: bool,
    pub eaten_score: u32,
    /// Countdown before this ghost starts exiting the house
    pub house_timer: f32,
    pub speed_mult: f32,
    /// The tile centre we are currently moving toward
    target_col: i32,
    target_row: i32,
    /// Frighten duration stored while ghost is still in house/exiting
    pending_frighten_timer: f32,
}

impl Ghost {
    pub fn new(ghost_type: GhostType) -> Self {
        // Blinky starts outside immediately; others wait inside
        let (x, y, house_timer, mode) = match ghost_type {
            GhostType::Blinky => (EXIT_COL as f32, EXIT_ROW as f32, 0.0,  GhostMode::Scatter),
            GhostType::Pinky  => (14.0,            14.0,            0.5,  GhostMode::House),
            GhostType::Inky   => (12.0,            14.0,            3.0,  GhostMode::House),
            GhostType::Clyde  => (16.0,            14.0,            5.0, GhostMode::House),
        };
        let tc = x as i32 - 1;
        let tr = y as i32;
        Ghost {
            ghost_type, x, y,
            dir: Direction::Left,
            mode,
            frightened_timer: 0.0,
            flash_timer: 0.0,
            flashing: false,
            eaten_score: 200,
            house_timer,
            speed_mult: 1.0,
            target_col: tc,
            target_row: tr,
            pending_frighten_timer: 0.0,
        }
    }

    pub fn reset(&mut self) {
        let (x, y, house_timer, mode) = match self.ghost_type {
            GhostType::Blinky => (EXIT_COL as f32, EXIT_ROW as f32, 0.0,  GhostMode::Scatter),
            GhostType::Pinky  => (14.0,            14.0,            0.5,  GhostMode::House),
            GhostType::Inky   => (12.0,            14.0,            3.0,  GhostMode::House),
            GhostType::Clyde  => (16.0,            14.0,            5.0, GhostMode::House),
        };
        self.x = x; self.y = y;
        self.dir = Direction::Left;
        self.mode = mode;
        self.frightened_timer = 0.0;
        self.flashing = false;
        self.house_timer = house_timer;
        self.pending_frighten_timer = 0.0;
        self.target_col = x as i32 - 1;
        self.target_row = y as i32;
    }

    pub fn frighten(&mut self, duration: f32) {
        if self.mode == GhostMode::Eaten {
            return; // already dead, ignore
        }
        // Ghosts still in the house or exiting store a pending frighten.
        // They'll turn blue as soon as they reach the open maze.
        if matches!(self.mode, GhostMode::House | GhostMode::Exiting) {
            self.pending_frighten_timer = duration;
            return;
        }
        self.mode = GhostMode::Frightened;
        self.frightened_timer = duration;
        self.flashing = false;
        // Reverse direction
        self.dir = self.dir.opposite();
        let (dx, dy) = self.dir.delta();
        let col = self.x.round() as i32;
        let row = self.y.round() as i32;
        self.target_col = col + dx as i32;
        self.target_row = row + dy as i32;
    }

    pub fn eat(&mut self) {
        self.mode = GhostMode::Eaten;
        self.frightened_timer = 0.0;
        self.flashing = false;
        // Snap to nearest tile and head for the house entrance column
        self.x = self.x.round();
        self.y = self.y.round();
        self.target_col = self.x as i32;
        self.target_row = self.y as i32;
    }

    pub fn update(&mut self, dt: f32, maze: &Maze, player: &Player, blinky_x: f32, blinky_y: f32) {
        // Tick frightened timer regardless of other state
        if self.mode == GhostMode::Frightened {
            self.frightened_timer -= dt;
            if self.frightened_timer <= 2.0 {
                self.flash_timer += dt;
                if self.flash_timer >= 0.25 {
                    self.flash_timer = 0.0;
                    self.flashing = !self.flashing;
                }
            }
            if self.frightened_timer <= 0.0 {
                self.mode = GhostMode::Chase;
                self.flashing = false;
            }
        }

        match self.mode {
            GhostMode::House    => self.update_house(dt),
            GhostMode::Exiting  => self.update_exiting(dt, maze),
            _                   => self.update_normal(dt, maze, player, blinky_x, blinky_y),
        }
    }

    // ── House: bounce and wait for timer ────────────────────────────────────

    fn update_house(&mut self, dt: f32) {
        self.house_timer -= dt;
        // Gentle bounce up/down while waiting
        self.y += self.dir.delta().1 * GHOST_BASE_SPEED * 0.3 * dt;
        if self.y > 14.5 { self.dir = Direction::Up; }
        if self.y < 13.5 { self.dir = Direction::Down; }

        if self.house_timer <= 0.0 {
            self.mode = GhostMode::Exiting;
            // Always start exit from a clean known position
            self.x = EXIT_COL as f32;
            self.y = 14.0;
            self.dir = Direction::Up;
        }
    }

    // ── Exiting: navigate from house interior up through the door ───────────

    fn update_exiting(&mut self, dt: f32, _maze: &Maze) {
        let speed = GHOST_BASE_SPEED * self.speed_mult * dt;

        // Step 1: slide to centre column (col 14)
        if (self.x - EXIT_COL as f32).abs() > 0.05 {
            let dx = (EXIT_COL as f32 - self.x).signum();
            self.x += dx * speed;
            if (self.x - EXIT_COL as f32).abs() <= speed {
                self.x = EXIT_COL as f32;
            }
            return;
        }
        self.x = EXIT_COL as f32;

        // Step 2: move upward from y=14 through the door to EXIT_ROW=11
        if self.y > EXIT_ROW as f32 {
            self.y -= speed;
            if self.y <= EXIT_ROW as f32 {
                self.y = EXIT_ROW as f32;
            }
            return;
        }

        // Done — now in the open maze
        self.y = EXIT_ROW as f32;
        // Apply any pending frighten from a power pill eaten while we were inside
        if self.pending_frighten_timer > 0.0 {
            self.mode = GhostMode::Frightened;
            self.frightened_timer = self.pending_frighten_timer;
            self.pending_frighten_timer = 0.0;
            self.flashing = false;
        } else {
            self.mode = GhostMode::Scatter;
        }
        self.dir = Direction::Left;
        self.target_col = EXIT_COL - 1;
        self.target_row = EXIT_ROW;
    }

    // ── Normal movement (Chase / Scatter / Frightened / Eaten) ──────────────

    fn update_normal(&mut self, dt: f32, maze: &Maze, player: &Player, blinky_x: f32, blinky_y: f32) {
        // Eaten ghosts use a direct homing path — no tile AI needed
        if self.mode == GhostMode::Eaten {
            self.update_eaten_homing(dt);
            return;
        }

        let speed = self.current_speed() * dt;

        if self.has_arrived(speed) {
            self.x = self.target_col as f32;
            self.y = self.target_row as f32;

            let chase_target = self.get_target(player, blinky_x, blinky_y);
            let next_dir = self.choose_direction(chase_target, maze);
            self.dir = next_dir;

            let (dx, dy) = self.dir.delta();
            let nc = self.x as i32 + dx as i32;
            let nr = self.y as i32 + dy as i32;

            if maze.is_walkable_for_ghost(nc, nr) {
                self.target_col = nc;
                self.target_row = nr;
            }
        }

        let (dx, dy) = self.dir.delta();
        self.x += dx * speed;
        self.y += dy * speed;

        // Tunnel wrap
        if self.x < -0.5 {
            self.x = MAZE_COLS as f32 - 0.5;
            self.target_col = MAZE_COLS as i32 - 1;
        }
        if self.x > MAZE_COLS as f32 - 0.5 {
            self.x = 0.5;
            self.target_col = 0;
        }
    }

    /// Eaten ghost homes directly to the house entrance using smooth interpolation.
    /// Phase 1: slide horizontally to EXIT_COL.
    /// Phase 2: slide vertically down to EXIT_ROW.
    /// Phase 3: teleport inside house and switch to Exiting.
    fn update_eaten_homing(&mut self, dt: f32) {
        let speed = GHOST_BASE_SPEED * self.speed_mult * 2.0 * dt;
        let target_x = EXIT_COL as f32;
        let target_y = EXIT_ROW as f32;

        // Phase 1: align column
        if (self.x - target_x).abs() > 0.1 {
            let dx = (target_x - self.x).signum();
            self.x += dx * speed;
            if (self.x - target_x).abs() <= speed { self.x = target_x; }
            return;
        }
        self.x = target_x;

        // Phase 2: move to EXIT_ROW
        if (self.y - target_y).abs() > 0.1 {
            let dy = (target_y - self.y).signum();
            self.y += dy * speed;
            if (self.y - target_y).abs() <= speed { self.y = target_y; }
            return;
        }

        // Arrived at house entrance — drop inside and respawn
        self.mode = GhostMode::Exiting;
        self.x = EXIT_COL as f32;
        self.y = 14.0;
        self.dir = Direction::Up;
        self.target_col = EXIT_COL;
        self.target_row = EXIT_ROW;
    }

    fn has_arrived(&self, speed: f32) -> bool {
        let tx = self.target_col as f32;
        let ty = self.target_row as f32;
        let threshold = speed + 0.05;
        (self.x - tx).abs() < threshold && (self.y - ty).abs() < threshold
    }

    fn current_speed(&self) -> f32 {
        match self.mode {
            GhostMode::Frightened => GHOST_BASE_SPEED * self.speed_mult * 0.5,
            GhostMode::Eaten      => GHOST_BASE_SPEED * self.speed_mult * 2.0,
            _                     => GHOST_BASE_SPEED * self.speed_mult,
        }
    }

    fn get_target(&self, player: &Player, blinky_x: f32, blinky_y: f32) -> (f32, f32) {
        match self.mode {
            GhostMode::Frightened => {
                let mut rng = rand::thread_rng();
                (rng.gen_range(0.0..28.0_f32), rng.gen_range(0.0..31.0_f32))
            }
            GhostMode::Eaten   => (EXIT_COL as f32, EXIT_ROW as f32),
            GhostMode::Scatter => self.scatter_target(),
            GhostMode::Chase   => self.chase_target(player, blinky_x, blinky_y),
            _                  => (EXIT_COL as f32, EXIT_ROW as f32),
        }
    }

    fn scatter_target(&self) -> (f32, f32) {
        match self.ghost_type {
            GhostType::Blinky => (25.0,  0.0),
            GhostType::Pinky  => ( 2.0,  0.0),
            GhostType::Inky   => (27.0, 30.0),
            GhostType::Clyde  => ( 0.0, 30.0),
        }
    }

    fn chase_target(&self, player: &Player, blinky_x: f32, blinky_y: f32) -> (f32, f32) {
        let px = player.x;
        let py = player.y;
        let (pdx, pdy) = player.dir.delta();
        match self.ghost_type {
            GhostType::Blinky => (px, py),
            GhostType::Pinky  => (px + pdx * 4.0, py + pdy * 4.0),
            GhostType::Inky   => {
                let ahead_x = px + pdx * 2.0;
                let ahead_y = py + pdy * 2.0;
                (ahead_x + (ahead_x - blinky_x), ahead_y + (ahead_y - blinky_y))
            }
            GhostType::Clyde => {
                let dist = ((self.x - px).powi(2) + (self.y - py).powi(2)).sqrt();
                if dist > 8.0 { (px, py) } else { self.scatter_target() }
            }
        }
    }

    /// Direction choice for eaten ghosts: no reverse restriction, can use ghost door.
    fn choose_direction_eaten(&self, target: (f32, f32), maze: &Maze) -> Direction {
        let col = self.x.round() as i32;
        let row = self.y.round() as i32;
        let dirs = [Direction::Up, Direction::Left, Direction::Down, Direction::Right];

        let best = dirs.iter()
            .filter(|&&d| {
                let (dx, dy) = d.delta();
                maze.is_walkable_for_ghost(col + dx as i32, row + dy as i32)
            })
            .min_by(|&&a, &&b| {
                let (ax, ay) = a.delta();
                let (bx, by) = b.delta();
                let da = (col as f32 + ax - target.0).powi(2) + (row as f32 + ay - target.1).powi(2);
                let db = (col as f32 + bx - target.0).powi(2) + (row as f32 + by - target.1).powi(2);
                da.partial_cmp(&db).unwrap()
            });

        best.copied().unwrap_or(self.dir)
    }

    fn choose_direction(&self, target: (f32, f32), maze: &Maze) -> Direction {
        let col = self.x.round() as i32;
        let row = self.y.round() as i32;
        let opposite = self.dir.opposite();

        // Classic priority: Up, Left, Down, Right
        let dirs = [Direction::Up, Direction::Left, Direction::Down, Direction::Right];

        let best = dirs.iter()
            .filter(|&&d| d != opposite)
            .filter(|&&d| {
                let (dx, dy) = d.delta();
                maze.is_walkable_for_ghost(col + dx as i32, row + dy as i32)
            })
            .min_by(|&&a, &&b| {
                let (ax, ay) = a.delta();
                let (bx, by) = b.delta();
                let da = (col as f32 + ax - target.0).powi(2) + (row as f32 + ay - target.1).powi(2);
                let db = (col as f32 + bx - target.0).powi(2) + (row as f32 + by - target.1).powi(2);
                da.partial_cmp(&db).unwrap()
            });

        if let Some(&d) = best {
            return d;
        }

        // Dead end — allow reversing
        let (ox, oy) = opposite.delta();
        if maze.is_walkable_for_ghost(col + ox as i32, row + oy as i32) {
            return opposite;
        }

        self.dir
    }

    pub fn color(&self) -> (f32, f32, f32) {
        match self.mode {
            GhostMode::Frightened => {
                if self.flashing { (1.0, 1.0, 1.0) } else { (0.1, 0.1, 0.8) }
            }
            GhostMode::Eaten => (0.3, 0.3, 0.3),
            _ => match self.ghost_type {
                GhostType::Blinky => (1.0, 0.1, 0.1),
                GhostType::Pinky  => (1.0, 0.6, 0.8),
                GhostType::Inky   => (0.2, 0.9, 0.9),
                GhostType::Clyde  => (1.0, 0.6, 0.1),
            }
        }
    }
}
