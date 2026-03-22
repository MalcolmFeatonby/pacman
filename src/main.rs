mod maze;
mod player;
mod ghost;
mod fruit;
mod levels;
mod game;

use ggez::{Context, GameResult, ContextBuilder};
use ggez::event::{self, EventHandler};
use ggez::graphics::{self, Color, DrawMode, DrawParam, Mesh, MeshBuilder, Text, TextFragment, PxScale, Canvas};
use ggez::input::keyboard::{KeyCode, KeyInput};
use ggez::conf::{WindowMode, WindowSetup};
use glam::Vec2;

use game::{Game, GameState};
use player::Direction;
use ghost::GhostMode;
use levels::{MAZE_COLS, MAZE_ROWS, get_level_config};
use maze::Tile;

const TILE: f32 = 20.0;
const OFFSET_X: f32 = 20.0;
const OFFSET_Y: f32 = 60.0;
const WIN_W: f32 = TILE * MAZE_COLS as f32 + OFFSET_X * 2.0;
const WIN_H: f32 = TILE * MAZE_ROWS as f32 + OFFSET_Y + 40.0;

struct PacmanApp {
    game: Game,
}

impl PacmanApp {
    fn new(_ctx: &mut Context) -> Self {
        PacmanApp { game: Game::new() }
    }

    fn tx(&self, col: f32) -> f32 { OFFSET_X + col * TILE }
    fn ty(&self, row: f32) -> f32 { OFFSET_Y + row * TILE }

    fn draw_maze(&self, ctx: &mut Context, canvas: &mut Canvas) -> GameResult {
        let config = get_level_config(self.game.level);
        let (wr, wg, wb) = config.wall_color;
        let (ir, ig, ib) = config.wall_inner;
        let wall_outer = Color::new(wr, wg, wb, 1.0);
        let wall_inner = Color::new(ir, ig, ib, 1.0);

        let mut mb = MeshBuilder::new();

        for row in 0..MAZE_ROWS {
            for col in 0..MAZE_COLS {
                let tile = self.game.maze.tiles[row][col];
                let x = self.tx(col as f32);
                let y = self.ty(row as f32);

                match tile {
                    Tile::Wall => {
                        mb.rectangle(DrawMode::fill(), [x, y, TILE, TILE].into(), wall_outer)?;
                        mb.rectangle(DrawMode::fill(), [x + 2.0, y + 2.0, TILE - 4.0, TILE - 4.0].into(), wall_inner)?;
                    }
                    Tile::Dot => {
                        mb.circle(DrawMode::fill(), Vec2::new(x + TILE / 2.0, y + TILE / 2.0), 2.0, 0.1, Color::from_rgb(255, 220, 180))?;
                    }
                    Tile::PowerPill => {
                        mb.circle(DrawMode::fill(), Vec2::new(x + TILE / 2.0, y + TILE / 2.0), 5.5, 0.1, Color::from_rgb(255, 220, 180))?;
                    }
                    Tile::GhostDoor => {
                        mb.rectangle(DrawMode::fill(), [x, y + TILE * 0.35, TILE, TILE * 0.3].into(), Color::from_rgb(255, 180, 255))?;
                    }
                    Tile::Empty => {}
                }
            }
        }

        let mesh = Mesh::from_data(ctx, mb.build());
        canvas.draw(&mesh, DrawParam::default());
        Ok(())
    }

    fn draw_player(&self, ctx: &mut Context, canvas: &mut Canvas) -> GameResult {
        let p = &self.game.player;

        if !p.alive && self.game.state == GameState::PacmanDying {
            let t = 1.0 - (self.game.state_timer / 2.5).max(0.0);
            let r = TILE * 0.45 * (1.0 - t);
            if r > 0.5 {
                let mut mb = MeshBuilder::new();
                mb.circle(DrawMode::fill(), Vec2::new(self.tx(p.x) + TILE / 2.0, self.ty(p.y) + TILE / 2.0), r, 0.05, Color::YELLOW)?;
                let mesh = Mesh::from_data(ctx, mb.build());
                canvas.draw(&mesh, DrawParam::default());
            }
            return Ok(());
        }
        if !p.alive { return Ok(()); }

        let cx = self.tx(p.x) + TILE / 2.0;
        let cy = self.ty(p.y) + TILE / 2.0;
        let r = TILE * 0.45;
        let mouth = p.mouth_angle;

        let angle_offset: f32 = match p.dir {
            Direction::Right => 0.0,
            Direction::Down  => std::f32::consts::FRAC_PI_2,
            Direction::Left  => std::f32::consts::PI,
            Direction::Up    => -std::f32::consts::FRAC_PI_2,
            Direction::None  => 0.0,
        };

        let mut mb = MeshBuilder::new();
        let segments = 32;
        let start_angle = angle_offset + mouth;
        let end_angle = angle_offset + std::f32::consts::TAU - mouth;
        let mut verts: Vec<Vec2> = vec![Vec2::new(cx, cy)];
        for i in 0..=segments {
            let a = start_angle + (end_angle - start_angle) * (i as f32 / segments as f32);
            verts.push(Vec2::new(cx + a.cos() * r, cy + a.sin() * r));
        }
        mb.polygon(DrawMode::fill(), &verts, Color::YELLOW)?;
        let mesh = Mesh::from_data(ctx, mb.build());
        canvas.draw(&mesh, DrawParam::default());
        Ok(())
    }

    fn draw_ghost(&self, ctx: &mut Context, canvas: &mut Canvas, g: &ghost::Ghost) -> GameResult {
        if g.mode == GhostMode::House { return Ok(()); }

        let cx = self.tx(g.x);
        let cy = self.ty(g.y);
        let (r, gr, b) = g.color();
        let color = Color::new(r, gr, b, 1.0);

        let mut mb = MeshBuilder::new();
        let gw = TILE * 0.9;
        let gh = TILE * 0.9;
        let ox = cx + TILE * 0.05;
        let oy = cy + TILE * 0.05;

        if g.mode == GhostMode::Eaten {
            let eye_y = oy + gh * 0.3;
            let eye_r = gw * 0.12;
            mb.circle(DrawMode::fill(), Vec2::new(ox + gw * 0.3, eye_y), eye_r, 0.1, Color::WHITE)?;
            mb.circle(DrawMode::fill(), Vec2::new(ox + gw * 0.7, eye_y), eye_r, 0.1, Color::WHITE)?;
            mb.circle(DrawMode::fill(), Vec2::new(ox + gw * 0.3, eye_y), eye_r * 0.5, 0.1, Color::from_rgb(0, 0, 200))?;
            mb.circle(DrawMode::fill(), Vec2::new(ox + gw * 0.7, eye_y), eye_r * 0.5, 0.1, Color::from_rgb(0, 0, 200))?;
        } else {
            let top_cx = ox + gw / 2.0;
            let top_cy = oy + gw / 2.0;
            let body_r = gw / 2.0;

            let segs = 20;
            let mut body: Vec<Vec2> = Vec::new();
            for i in 0..=segs {
                let a = std::f32::consts::PI + std::f32::consts::PI * (i as f32 / segs as f32);
                body.push(Vec2::new(top_cx + a.cos() * body_r, top_cy + a.sin() * body_r));
            }
            let waves = 3;
            let wave_w = gw / (waves as f32 * 2.0);
            let bottom_y = oy + gh;
            for i in 0..=(waves * 2) {
                let wx = ox + i as f32 * wave_w;
                let wy = if i % 2 == 0 { bottom_y } else { bottom_y - wave_w * 0.8 };
                body.push(Vec2::new(wx, wy));
            }
            if body.len() >= 3 {
                mb.polygon(DrawMode::fill(), &body, color)?;
            }

            let eye_y = oy + gh * 0.3;
            let eye_r = gw * 0.14;
            mb.circle(DrawMode::fill(), Vec2::new(ox + gw * 0.3, eye_y), eye_r, 0.1, Color::WHITE)?;
            mb.circle(DrawMode::fill(), Vec2::new(ox + gw * 0.7, eye_y), eye_r, 0.1, Color::WHITE)?;
            mb.circle(DrawMode::fill(), Vec2::new(ox + gw * 0.3, eye_y), eye_r * 0.5, 0.1, Color::from_rgb(0, 0, 200))?;
            mb.circle(DrawMode::fill(), Vec2::new(ox + gw * 0.7, eye_y), eye_r * 0.5, 0.1, Color::from_rgb(0, 0, 200))?;
        }

        let mesh = Mesh::from_data(ctx, mb.build());
        canvas.draw(&mesh, DrawParam::default());
        Ok(())
    }

    fn draw_fruit(&self, ctx: &mut Context, canvas: &mut Canvas) -> GameResult {
        let f = &self.game.fruit;
        if !f.active { return Ok(()); }

        let cx = self.tx(f.x) + TILE / 2.0;
        let cy = self.ty(f.y) + TILE / 2.0 + f.bob_offset();

        if f.eaten {
            // Show score value floating up
            let alpha = (f.eaten_display_timer / 1.2).min(1.0);
            let rise = (1.0 - f.eaten_display_timer / 1.2) * 15.0;
            let txt = Text::new(TextFragment::new(format!("{}", f.score))
                .color(Color::new(1.0, 1.0, 0.0, alpha))
                .scale(PxScale::from(18.0)));
            canvas.draw(&txt, DrawParam::default().dest(Vec2::new(cx - 15.0, cy - 10.0 - rise)));
            return Ok(());
        }

        let (r, g, b) = f.fruit_type.color();
        let color = Color::new(r, g, b, 1.0);

        let mut mb = MeshBuilder::new();
        // Body
        mb.circle(DrawMode::fill(), Vec2::new(cx, cy), TILE * 0.42, 0.1, color)?;
        // Highlight
        mb.circle(DrawMode::fill(), Vec2::new(cx - TILE * 0.12, cy - TILE * 0.12), TILE * 0.1, 0.1,
            Color::new(1.0, 1.0, 1.0, 0.4))?;
        // Stem
        mb.line(&[
            Vec2::new(cx, cy - TILE * 0.42),
            Vec2::new(cx + TILE * 0.18, cy - TILE * 0.65),
        ], 2.5, Color::from_rgb(30, 160, 30))?;
        // Leaf
        mb.line(&[
            Vec2::new(cx + TILE * 0.05, cy - TILE * 0.52),
            Vec2::new(cx + TILE * 0.28, cy - TILE * 0.52),
        ], 2.0, Color::from_rgb(30, 160, 30))?;

        let mesh = Mesh::from_data(ctx, mb.build());
        canvas.draw(&mesh, DrawParam::default());
        Ok(())
    }

    fn draw_hud(&self, ctx: &mut Context, canvas: &mut Canvas) -> GameResult {
        let score_txt = Text::new(TextFragment::new(format!("SCORE: {}", self.game.score))
            .color(Color::WHITE).scale(PxScale::from(18.0)));
        canvas.draw(&score_txt, DrawParam::default().dest(Vec2::new(OFFSET_X, 10.0)));

        let hi_txt = Text::new(TextFragment::new(format!("HI: {}", self.game.high_score))
            .color(Color::WHITE).scale(PxScale::from(18.0)));
        canvas.draw(&hi_txt, DrawParam::default().dest(Vec2::new(WIN_W / 2.0 - 50.0, 10.0)));

        let lvl_txt = Text::new(TextFragment::new(format!("LEVEL: {}", self.game.level))
            .color(Color::YELLOW).scale(PxScale::from(18.0)));
        canvas.draw(&lvl_txt, DrawParam::default().dest(Vec2::new(WIN_W - 120.0, 10.0)));

        // Lives
        for i in 0..self.game.lives {
            let lx = OFFSET_X + i as f32 * 22.0;
            let ly = WIN_H - 30.0;
            let mut mb = MeshBuilder::new();
            let segs = 20;
            let mouth = 0.3f32;
            let mut verts: Vec<Vec2> = vec![Vec2::new(lx + 8.0, ly + 8.0)];
            for j in 0..=segs {
                let a = mouth + (std::f32::consts::TAU - mouth * 2.0) * (j as f32 / segs as f32);
                verts.push(Vec2::new(lx + 8.0 + a.cos() * 8.0, ly + 8.0 + a.sin() * 8.0));
            }
            mb.polygon(DrawMode::fill(), &verts, Color::YELLOW)?;
            let mesh = Mesh::from_data(ctx, mb.build());
            canvas.draw(&mesh, DrawParam::default());
        }

        // Score popups
        for popup in &self.game.score_popups {
            if popup.value == 0 {
                // Extra life awarded
                let txt = Text::new(TextFragment::new("EXTRA LIFE!")
                    .color(Color::new(0.0, 1.0, 0.3, popup.timer.min(1.0)))
                    .scale(PxScale::from(16.0)));
                canvas.draw(&txt, DrawParam::default().dest(Vec2::new(self.tx(popup.x) - 30.0, self.ty(popup.y) - 10.0)));
            } else {
                let txt = Text::new(TextFragment::new(format!("{}", popup.value))
                    .color(Color::new(1.0, 1.0, 0.0, popup.timer.min(1.0)))
                    .scale(PxScale::from(14.0)));
                canvas.draw(&txt, DrawParam::default().dest(Vec2::new(self.tx(popup.x), self.ty(popup.y) - 10.0)));
            }
        }

        Ok(())
    }

    fn draw_overlay(&self, canvas: &mut Canvas) -> GameResult {
        match self.game.state {
            GameState::Ready => {
                let txt = Text::new(TextFragment::new("READY!")
                    .color(Color::YELLOW).scale(PxScale::from(28.0)));
                canvas.draw(&txt, DrawParam::default().dest(Vec2::new(WIN_W / 2.0 - 45.0, self.ty(17.0))));
            }
            GameState::GameOver => {
                let txt = Text::new(TextFragment::new("GAME OVER")
                    .color(Color::RED).scale(PxScale::from(32.0)));
                canvas.draw(&txt, DrawParam::default().dest(Vec2::new(WIN_W / 2.0 - 70.0, self.ty(15.0))));
                let sub = Text::new(TextFragment::new("Press R to restart")
                    .color(Color::WHITE).scale(PxScale::from(18.0)));
                canvas.draw(&sub, DrawParam::default().dest(Vec2::new(WIN_W / 2.0 - 80.0, self.ty(17.0))));
            }
            GameState::LevelComplete => {
                let txt = Text::new(TextFragment::new(format!("LEVEL {} COMPLETE!", self.game.level - 1))
                    .color(Color::from_rgb(0, 255, 100)).scale(PxScale::from(26.0)));
                canvas.draw(&txt, DrawParam::default().dest(Vec2::new(WIN_W / 2.0 - 100.0, self.ty(15.0))));
            }
            _ => {}
        }
        Ok(())
    }
}

impl EventHandler for PacmanApp {
    fn update(&mut self, ctx: &mut Context) -> GameResult {
        let dt = ctx.time.delta().as_secs_f32();
        self.game.update(dt);
        Ok(())
    }

    fn draw(&mut self, ctx: &mut Context) -> GameResult {
        let mut canvas = Canvas::from_frame(ctx, Color::BLACK);

        self.draw_maze(ctx, &mut canvas)?;
        self.draw_player(ctx, &mut canvas)?;

        // Collect ghost data to avoid borrow issues
        let ghost_data: Vec<ghost::Ghost> = self.game.ghosts.iter().map(|g| g.clone()).collect();

        for g in &ghost_data {
            self.draw_ghost(ctx, &mut canvas, g)?;
        }

        self.draw_fruit(ctx, &mut canvas)?;
        self.draw_hud(ctx, &mut canvas)?;
        self.draw_overlay(&mut canvas)?;

        canvas.finish(ctx)?;
        Ok(())
    }

    fn key_down_event(&mut self, _ctx: &mut Context, input: KeyInput, _repeat: bool) -> GameResult {
        if let Some(key) = input.keycode {
            match key {
                KeyCode::Up    | KeyCode::W => self.game.handle_input(Direction::Up),
                KeyCode::Down  | KeyCode::S => self.game.handle_input(Direction::Down),
                KeyCode::Left  | KeyCode::A => self.game.handle_input(Direction::Left),
                KeyCode::Right | KeyCode::D => self.game.handle_input(Direction::Right),
                KeyCode::R => {
                    if self.game.state == GameState::GameOver {
                        self.game.restart();
                    }
                }
                _ => {}
            }
        }
        Ok(())
    }
}

fn main() -> GameResult {
    let (mut ctx, event_loop) = ContextBuilder::new("pacman", "Kiro")
        .window_setup(WindowSetup::default().title("PAC-MAN"))
        .window_mode(WindowMode::default().dimensions(WIN_W, WIN_H))
        .build()?;

    let app = PacmanApp::new(&mut ctx);
    event::run(ctx, event_loop, app)
}
