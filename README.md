# Pac-Man in Rust

> **All credit for Pac-Man goes to Namco and its creator Toru Iwatani.**
> This project is a non-commercial computer science experiment — a faithful recreation
> of an iconic game built purely to explore what AI-assisted development looks like in practice.
> It is not for sale, not for distribution, and makes no claim on the original IP.

---

## What is this?

A clone of the classic 1980 Pac-Man arcade game, written in Rust and running natively on Windows.
The entire project — from blank workspace to a playable game with multiple levels, ghost AI,
fruit, scoring, and extra lives — was built in **14 prompts** using [Kiro](https://kiro.dev),
an AI-powered IDE. No hand-written code outside of what the AI produced.

The experiment was simple: *how few prompts does it take to recreate Pac-Man from scratch?*
Turns out the answer is 14.

---

## How to run

```bash
cd pacman
cargo run --release
```

Requires Rust (stable). On Windows, the ggez dependency needs the Visual C++ build tools.

### Controls

| Key | Action |
|-----|--------|
| Arrow keys / WASD | Move Pac-Man |
| R | Restart after Game Over |

---

## Features

- Full 28×31 tile maze rendering
- Pac-Man with mouth animation and direction buffering
- 4 ghosts with authentic AI behaviours:
  - **Blinky** (red) — directly chases Pac-Man
  - **Pinky** (pink) — ambushes 4 tiles ahead of Pac-Man
  - **Inky** (cyan) — flanks using Blinky's position as a vector
  - **Clyde** (orange) — chases when far, retreats when close
- Ghost house exit sequence (Blinky + Pinky immediately, Inky at 3s, Clyde at 5s)
- Scatter / chase mode cycling
- Power pills — all 4 ghosts turn blue (including those still in the house)
- Eaten ghosts: eyes race directly home, respawn inside the house, re-emerge normally
- Tunnel warp on both sides of row 14
- 5 unique maze layouts that cycle across levels, each with a distinct wall colour:
  - Level 1 — Classic blue
  - Level 2 — Orange (wider corridors, dead-end pockets)
  - Level 3 — Green (open upper section, cross-pattern)
  - Level 4 — Yellow (zigzag upper corridors)
  - Level 5 — Red (asymmetric lower section, extra power pills)
- Fruit that moves around the maze following open corridors, with bob animation and score popup
- Progressive difficulty — ghost and player speed increase each level
- Unique fruit per level: Cherry → Strawberry → Orange → Apple → Melon → Galaxian → Bell → Key
- Extra lives awarded at escalating score thresholds (10k, 30k, 60k, 100k, 150k, ...)
- Score, high score, level, and lives HUD
- Game over and level complete screens

---

## Tech stack

| Library | Version | Purpose |
|---------|---------|---------|
| [ggez](https://ggez.rs) | 0.9 | 2D game framework (window, input, rendering) |
| [glam](https://docs.rs/glam) | (via ggez) | Vector math (Vec2) |
| [rand](https://docs.rs/rand) | 0.8 | Frightened ghost random movement |
| Rust std | stable | Everything else |

ggez uses the Canvas-based API introduced in 0.9 (`canvas.draw()` rather than the older `graphics::draw()`).

---

## Project structure

```
pacman/
├── src/
│   ├── main.rs       # Window setup, event loop, all rendering
│   ├── game.rs       # Game state, update loop, collision, scoring
│   ├── maze.rs       # Tile map, walkability checks
│   ├── player.rs     # Pac-Man movement, mouth animation, tile-locking
│   ├── ghost.rs      # Ghost AI, modes, eaten homing, frighten logic
│   ├── fruit.rs      # Fruit spawning, waypoint movement, bob animation
│   └── levels.rs     # 5 maze layouts, level configs, fruit types, wall colours
├── Cargo.toml
└── README.md
```

---

## Architecture & design

### Entity relationship diagram

The core data model. `Game` owns everything; `Maze` is the shared read-only world that all
moving entities query for walkability.

```mermaid
erDiagram
    GAME {
        u32 score
        u32 high_score
        u32 lives
        u32 level
        GameState state
        f32 mode_timer
        bool scatter_phase
        u32 dots_eaten
        u32 eaten_ghost_count
        u32 extra_lives_earned
    }

    MAZE {
        Vec_Vec_Tile tiles
        u32 total_dots
    }

    TILE {
        enum Wall
        enum Dot
        enum PowerPill
        enum Empty
        enum GhostDoor
    }

    PLAYER {
        f32 x
        f32 y
        Direction dir
        Direction next_dir
        f32 mouth_angle
        bool alive
        f32 speed_mult
    }

    GHOST {
        GhostType ghost_type
        f32 x
        f32 y
        Direction dir
        GhostMode mode
        f32 frightened_timer
        f32 house_timer
        f32 pending_frighten_timer
        f32 speed_mult
    }

    GHOST_MODE {
        enum Chase
        enum Scatter
        enum Frightened
        enum Eaten
        enum House
        enum Exiting
    }

    FRUIT {
        FruitType fruit_type
        f32 x
        f32 y
        f32 timer
        bool active
        bool eaten
        u32 score
        int waypoint_idx
    }

    LEVEL_CONFIG {
        f32 ghost_speed_multiplier
        f32 player_speed_multiplier
        f32 frightened_duration
        FruitType fruit_type
        u32 fruit_score
        tuple wall_color
        tuple wall_inner
    }

    SCORE_POPUP {
        f32 x
        f32 y
        u32 value
        f32 timer
    }

    GAME ||--|| MAZE : owns
    GAME ||--|| PLAYER : owns
    GAME ||--o{ GHOST : owns
    GAME ||--|| FRUIT : owns
    GAME ||--o{ SCORE_POPUP : owns
    GAME }o--|| LEVEL_CONFIG : reads
    MAZE ||--o{ TILE : contains
    GHOST }o--|| GHOST_MODE : has
    GHOST }o--|| MAZE : queries
    PLAYER }o--|| MAZE : queries
    FRUIT }o--|| MAZE : references
```

---

### Data flow diagram — main control loop

Every frame ggez calls `update()` then `draw()`. This diagram shows how data flows through
one complete tick of the game loop.

```mermaid
flowchart TD
    A([ggez event loop]) --> B[update dt]
    B --> C{GameState?}

    C -->|Ready| D[Tick state_timer\nAuto-start when expired]
    C -->|PacmanDying| E[Tick state_timer\nReset round or Game Over]
    C -->|LevelComplete| F[Tick state_timer\nLoad next level]
    C -->|GameOver| G[Wait for R key]
    C -->|Playing| H[update_playing]

    H --> I[Tick mode_timer\nToggle scatter / chase]
    I --> J[player.update\nMove + tile-lock + warp]
    J --> K[maze.eat at player tile\nDot / PowerPill / Empty]

    K -->|Dot| L[score += 10\ndots_eaten++]
    K -->|PowerPill| M[score += 50\nCall frighten on all ghosts\nReset eaten_ghost_count]
    K -->|Empty| N[no-op]

    L --> O[Check fruit spawn\n70 dots / 170 dots]
    M --> O
    N --> O

    O --> P[ghost.update × 4\nHouse / Exiting / Normal / Eaten-homing]

    P --> Q[Ghost collision check]
    Q -->|Frightened ghost| R[ghost.eat\nscore += 200×2^n\nSpawn score popup]
    Q -->|Chase or Scatter ghost| S[player.alive = false\nlives--\nPacmanDying state]
    Q -->|Eaten / House / Exiting| T[no collision]

    R --> U[fruit.update\nMove along waypoints\nTick timers]
    S --> U
    T --> U

    U --> V{Fruit collision?}
    V -->|Yes| W[fruit.eat\nscore += fruit_score\nSpawn score popup]
    V -->|No| X[Check remaining dots]
    W --> X

    X -->|0 dots| Y[LevelComplete state]
    X -->|dots remain| Z[Check extra life threshold]

    Z -->|score >= threshold| AA[lives++\nSpawn EXTRA LIFE popup\nAdvance threshold]
    Z -->|below threshold| AB[Tick score_popups\nPrune expired]
    AA --> AB

    AB --> AC([draw])

    AC --> AD[draw_maze\nWall colour from LevelConfig]
    AD --> AE[draw_player\nPac-Man or death shrink]
    AE --> AF[draw_ghost × 4\nColour by mode]
    AF --> AG[draw_fruit\nBob offset + score popup]
    AG --> AH[draw_hud\nScore / HiScore / Level / Lives]
    AH --> AI[draw_overlay\nREADY / GAME OVER / LEVEL COMPLETE]
    AI --> A
```

---

### Ghost state machine

Each ghost independently transitions between six modes. The `pending_frighten_timer` field
bridges the gap when a power pill is eaten while a ghost is still inside the house.

```mermaid
stateDiagram-v2
    [*] --> House : spawn (Pinky / Inky / Clyde)
    [*] --> Scatter : spawn (Blinky)

    House --> Exiting : house_timer expires
    House --> House : power pill eaten\n(pending_frighten_timer set)

    Exiting --> Frightened : exits maze\npending_frighten_timer > 0
    Exiting --> Scatter : exits maze\nno pending frighten

    Scatter --> Chase : mode_timer cycles
    Chase --> Scatter : mode_timer cycles

    Scatter --> Frightened : power pill eaten
    Chase --> Frightened : power pill eaten

    Frightened --> Chase : frightened_timer expires
    Frightened --> Eaten : Pac-Man collision

    Eaten --> Exiting : eyes reach house entrance\n(col 14 row 11)
```

---

### Maze connectivity rule

All 5 maze layouts are verified by BFS before use. The critical structural constraint is that
**column 6 and column 21 must be open on row 8** — they are the only vertical passages
connecting the upper half of the maze (rows 0–8) to the middle section (rows 9–19).

```
Row 8 (required open cols marked with ↓):

W . . . . . . W W . . . . W W . . . . W W . . . . . . W
            ↑col6                   ↑col21
```

Rows 9–11 are solid walls except at col 6 and col 21, so any dot in the upper section that
cannot reach either of those columns is permanently isolated. The BFS check catches this
before the maze is ever used in-game.

---

## Ghost AI notes

Each ghost has a distinct **scatter target** (a corner of the maze) and a **chase target**:

| Ghost | Scatter corner | Chase behaviour |
|-------|---------------|-----------------|
| Blinky (red) | Top-right (25, 0) | Directly targets Pac-Man's tile |
| Pinky (pink) | Top-left (2, 0) | Targets 4 tiles ahead of Pac-Man |
| Inky (cyan) | Bottom-right (27, 30) | Reflects Blinky's position through a point 2 tiles ahead of Pac-Man |
| Clyde (orange) | Bottom-left (0, 30) | Chases when >8 tiles away, scatters when close |

At each tile intersection the ghost picks the direction that minimises Euclidean distance to
its current target, with one rule: it cannot reverse direction (except when switching to
frightened mode, which forces an immediate reversal).

Eaten ghosts skip the maze AI entirely. Their eyes interpolate directly to `(col 14, row 11)`
in two phases — first aligning horizontally, then sliding vertically — before dropping into
the house and re-emerging via the normal exit sequence.

---

## Credit & disclaimer

**Pac-Man** is a trademark of **Namco** (now Bandai Namco Entertainment).
The game was designed by **Toru Iwatani** and first released in arcades in 1980.
This project is an unofficial fan recreation for educational and experimental purposes only.
No copyright infringement is intended. This code is not for commercial use.
