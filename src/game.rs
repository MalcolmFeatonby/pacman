use crate::maze::{Maze, Tile};
use crate::player::{Player, Direction};
use crate::ghost::{Ghost, GhostType, GhostMode};
use crate::fruit::Fruit;
use crate::levels::get_level_config;

const SCATTER_DURATION: f32 = 7.0;
const CHASE_DURATION: f32 = 20.0;
const DOTS_FOR_FIRST_FRUIT: u32 = 70;
const DOTS_FOR_SECOND_FRUIT: u32 = 170;

/// Score thresholds for earning extra lives (gets harder each time).
/// First extra life at 10k, then 30k, 60k, 100k, 150k, ...
fn next_extra_life_threshold(lives_earned: u32) -> u32 {
    match lives_earned {
        0 => 10_000,
        1 => 30_000,
        2 => 60_000,
        3 => 100_000,
        4 => 150_000,
        n => 150_000 + (n - 4) * 75_000,
    }
}

#[derive(PartialEq, Debug, Clone, Copy)]
pub enum GameState {
    Ready,
    Playing,
    PacmanDying,
    LevelComplete,
    GameOver,
}

pub struct Game {
    pub maze: Maze,
    pub player: Player,
    pub ghosts: Vec<Ghost>,
    pub fruit: Fruit,
    pub score: u32,
    pub high_score: u32,
    pub lives: u32,
    pub level: u32,
    pub state: GameState,
    pub state_timer: f32,
    pub mode_timer: f32,
    pub scatter_phase: bool,
    pub eaten_ghost_count: u32,
    pub dots_eaten: u32,
    pub fruit_spawned_first: bool,
    pub fruit_spawned_second: bool,
    pub score_popups: Vec<ScorePopup>,
    /// How many extra lives have been awarded this game
    extra_lives_earned: u32,
    /// Score threshold for the next extra life
    next_extra_life: u32,
}

pub struct ScorePopup {
    pub x: f32,
    pub y: f32,
    pub value: u32,
    pub timer: f32,
}

impl Game {
    pub fn new() -> Self {
        let maze = Maze::from_level(1);
        let config = get_level_config(1);
        let fruit = Fruit::new(config.fruit_type, config.fruit_score);

        let mut ghosts = vec![
            Ghost::new(GhostType::Blinky),
            Ghost::new(GhostType::Pinky),
            Ghost::new(GhostType::Inky),
            Ghost::new(GhostType::Clyde),
        ];
        for g in &mut ghosts {
            g.speed_mult = config.ghost_speed_multiplier;
        }

        Game {
            maze,
            player: Player::new(),
            ghosts,
            fruit,
            score: 0,
            high_score: 0,
            lives: 3,
            level: 1,
            state: GameState::Ready,
            state_timer: 3.0,
            mode_timer: SCATTER_DURATION,
            scatter_phase: true,
            eaten_ghost_count: 0,
            dots_eaten: 0,
            fruit_spawned_first: false,
            fruit_spawned_second: false,
            score_popups: Vec::new(),
            extra_lives_earned: 0,
            next_extra_life: next_extra_life_threshold(0),
        }
    }

    pub fn handle_input(&mut self, dir: Direction) {
        self.player.next_dir = dir;
        if self.state == GameState::Ready {
            self.state = GameState::Playing;
            self.state_timer = 0.0;
        }
    }

    pub fn update(&mut self, dt: f32) {
        match self.state {
            GameState::Ready => {
                self.state_timer -= dt;
                if self.state_timer <= 0.0 {
                    self.state = GameState::Playing;
                }
            }
            GameState::Playing => self.update_playing(dt),
            GameState::PacmanDying => {
                self.state_timer -= dt;
                if self.state_timer <= 0.0 {
                    if self.lives == 0 {
                        self.state = GameState::GameOver;
                    } else {
                        self.reset_round();
                    }
                }
            }
            GameState::LevelComplete => {
                self.state_timer -= dt;
                if self.state_timer <= 0.0 {
                    self.next_level();
                }
            }
            GameState::GameOver => {}
        }

        // Update score popups
        self.score_popups.retain_mut(|p| { p.timer -= dt; p.timer > 0.0 });
    }

    fn update_playing(&mut self, dt: f32) {
        // Ghost mode cycling (scatter/chase) — only affects active ghosts
        self.mode_timer -= dt;
        if self.mode_timer <= 0.0 {
            self.scatter_phase = !self.scatter_phase;
            self.mode_timer = if self.scatter_phase { SCATTER_DURATION } else { CHASE_DURATION };
            for g in &mut self.ghosts {
                if g.mode == GhostMode::Chase || g.mode == GhostMode::Scatter {
                    g.mode = if self.scatter_phase { GhostMode::Scatter } else { GhostMode::Chase };
                }
            }
        }

        // Update player
        self.player.update(dt, &self.maze);

        // Eat dots
        let col = self.player.tile_col();
        let row = self.player.tile_row();
        if col < 28 && row < 31 {
            let tile = self.maze.eat(col, row);
            match tile {
                Tile::Dot => {
                    self.score += 10;
                    self.dots_eaten += 1;
                    self.check_fruit_spawn();
                }
                Tile::PowerPill => {
                    self.score += 50;
                    self.dots_eaten += 1;
                    self.eaten_ghost_count = 0;
                    let config = get_level_config(self.level);
                    for g in &mut self.ghosts {
                        g.frighten(config.frightened_duration);
                    }
                    self.check_fruit_spawn();
                }
                _ => {}
            }
        }

        // Update ghosts
        let blinky_pos = {
            let b = &self.ghosts[0];
            (b.x, b.y)
        };
        for i in 0..self.ghosts.len() {
            let bx = blinky_pos.0;
            let by = blinky_pos.1;
            self.ghosts[i].update(dt, &self.maze, &self.player, bx, by);
        }

        // Ghost collision
        let px = self.player.x;
        let py = self.player.y;
        for g in &mut self.ghosts {
            let dist = ((g.x - px).powi(2) + (g.y - py).powi(2)).sqrt();
            if dist < 0.8 {
                match g.mode {
                    GhostMode::Frightened => {
                        self.eaten_ghost_count += 1;
                        let pts = 200 * (1u32 << self.eaten_ghost_count.min(7));
                        g.eat();
                        self.score += pts;
                        self.score_popups.push(ScorePopup { x: g.x, y: g.y, value: pts, timer: 1.0 });
                    }
                    GhostMode::Chase | GhostMode::Scatter => {
                        self.player.alive = false;
                        self.lives = self.lives.saturating_sub(1);
                        self.state = GameState::PacmanDying;
                        self.state_timer = 2.5;
                        return;
                    }
                    _ => {}
                }
            }
        }

        // Fruit collision
        if self.fruit.active && !self.fruit.eaten {
            let dist = ((self.fruit.x - px).powi(2) + (self.fruit.y - py).powi(2)).sqrt();
            if dist < 0.8 {
                let pts = self.fruit.eat();
                self.score += pts;
                self.score_popups.push(ScorePopup { x: self.fruit.x, y: self.fruit.y, value: pts, timer: 1.5 });
            }
        }
        self.fruit.update(dt, &self.maze);

        // Check level complete
        if self.maze.remaining_dots() == 0 {
            self.state = GameState::LevelComplete;
            self.state_timer = 2.5;
        }

        if self.score > self.high_score {
            self.high_score = self.score;
        }

        // Extra life check
        if self.score >= self.next_extra_life {
            self.lives += 1;
            self.extra_lives_earned += 1;
            self.next_extra_life = next_extra_life_threshold(self.extra_lives_earned);
            self.score_popups.push(ScorePopup {
                x: self.player.x, y: self.player.y - 1.0,
                value: 0, // 0 signals "extra life" — renderer shows special text
                timer: 2.0,
            });
        }
    }

    fn check_fruit_spawn(&mut self) {
        if !self.fruit_spawned_first && self.dots_eaten >= DOTS_FOR_FIRST_FRUIT {
            self.fruit.spawn();
            self.fruit_spawned_first = true;
        } else if !self.fruit_spawned_second && self.dots_eaten >= DOTS_FOR_SECOND_FRUIT {
            self.fruit.spawn();
            self.fruit_spawned_second = true;
        }
    }

    fn reset_round(&mut self) {
        self.player.reset();
        for g in &mut self.ghosts {
            g.reset();
        }
        self.fruit.active = false;
        self.state = GameState::Ready;
        self.state_timer = 2.0;
        self.mode_timer = SCATTER_DURATION;
        self.scatter_phase = true;
        self.eaten_ghost_count = 0;
    }

    fn next_level(&mut self) {
        self.level += 1;
        self.maze.reset(self.level);
        self.player.reset();
        for g in &mut self.ghosts {
            g.reset();
        }
        let config = get_level_config(self.level);
        for g in &mut self.ghosts {
            g.speed_mult = config.ghost_speed_multiplier;
        }
        self.player.speed_mult = config.player_speed_multiplier;
        self.fruit = Fruit::new(config.fruit_type, config.fruit_score);
        self.dots_eaten = 0;
        self.fruit_spawned_first = false;
        self.fruit_spawned_second = false;
        self.state = GameState::Ready;
        self.state_timer = 3.0;
        self.mode_timer = SCATTER_DURATION;
        self.scatter_phase = true;
        self.eaten_ghost_count = 0;
    }

    pub fn restart(&mut self) {
        *self = Game::new();
    }
}
