## AGENTS.md Content

### 1. Project Overview
**Temple Run Clone** - An endless runner 3D game built with Bevy

**Core Gameplay Features:**
- Endless procedurally generated path
- Three-lane system (left, center, right)
- Obstacles to avoid (jump, slide, lane switch)
- Collectible coins
- Power-ups (magnet, shield, score multiplier)
- Increasing difficulty over time
- Score and distance tracking

---

### 2. Architecture: Hexagonal (Ports & Adapters)

```
src/
├── domain/                    # Core game logic (minimal external deps)
│   ├── mod.rs
│   ├── entities/
│   │   ├── mod.rs
│   │   ├── player.rs          # Player state & behavior
│   │   ├── player_test.rs
│   │   ├── obstacle.rs        # Obstacle types & properties
│   │   ├── obstacle_test.rs
│   │   ├── coin.rs
│   │   ├── coin_test.rs
│   │   ├── power_up.rs
│   │   └── power_up_test.rs
│   ├── services/
│   │   ├── mod.rs
│   │   ├── collision.rs       # Collision detection logic
│   │   ├── collision_test.rs
│   │   ├── scoring.rs         # Score calculation
│   │   ├── scoring_test.rs
│   │   ├── spawn.rs           # Spawn rules & patterns
│   │   └── spawn_test.rs
│   └── ports/
│       ├── mod.rs
│       ├── input.rs           # InputPort trait
│       ├── audio.rs           # AudioPort trait
│       └── persistence.rs     # PersistencePort trait (high scores, settings)
│
├── application/               # Use cases (orchestrates domain)
│   ├── mod.rs
│   ├── use_cases/
│   │   ├── mod.rs
│   │   ├── move_player.rs     # Player movement logic
│   │   ├── move_player_test.rs
│   │   ├── spawn_obstacles.rs
│   │   ├── spawn_obstacles_test.rs
│   │   ├── handle_collision.rs
│   │   └── handle_collision_test.rs
│   └── game_loop.rs           # Main game loop orchestration
│
├── adapters/                  # Infrastructure implementations
│   ├── mod.rs
│   ├── primary/               # Inbound adapters (controllers)
│   │   ├── mod.rs
│   │   ├── bevy_input.rs      # Implements InputPort using Bevy
│   │   └── bevy_systems.rs    # Bevy ECS systems
│   └── secondary/             # Outbound adapters (gateways)
│       ├── mod.rs
│       ├── bevy_audio.rs      # Implements AudioPort
│       ├── bevy_renderer.rs   # Rendering implementation
│       └── file_persistence.rs
│
├── config/                    # Game configuration constants
│   ├── mod.rs
│   └── game_settings.rs
│
└── main.rs                    # Composition root (wiring everything)
```

**Dependency Direction:**
- `domain` → no dependencies (only std + allowed Bevy types)
- `application` → depends on `domain`
- `adapters` → depends on `application` and `domain`
- `main.rs` → wires everything together

**Bevy Types in Domain:** Allowed when it simplifies the design (e.g., `Transform`, `Vec3` for positions). Avoid Bevy ECS components in domain entities - use plain Rust structs.

---

### 3. Test-Driven Development (TDD)

**STRICT REQUIREMENT: No code without tests first.**

**Workflow:**
1. **RED** - Write a failing test that describes the desired behavior
2. **GREEN** - Write the minimum code to make the test pass
3. **REFACTOR** - Improve code structure while keeping tests green

**Test Naming Convention:**
```rust
#[test]
fn should_<behavior>_when_<condition>() {
    // arrange
    // act
    // assert
}
```

**Test Organization:**
- Tests are colocated with source files
- Pattern: `foo.rs` + `foo_test.rs` in the same directory
- Each module includes its test file via `#[cfg(test)] mod foo_test;`

**Example:**
```rust
// src/domain/entities/player.rs
pub struct Player {
    pub lane: Lane,
    pub is_jumping: bool,
}

// src/domain/entities/player_test.rs
use super::*;

#[test]
fn should_be_in_center_lane_when_created() {
    let player = Player::new();
    assert_eq!(player.lane, Lane::Center);
}

#[test]
fn should_switch_to_left_lane_when_move_left_called() {
    let mut player = Player::new();
    player.move_left();
    assert_eq!(player.lane, Lane::Left);
}
```

---

### 4. Code Quality Standards

**Mandatory Checks (via Makefile):**
- `make lint` - Run clippy with warnings as errors
- `make test` - Run all tests
- `make format` - Format code with rustfmt
- `make check` - Quick compile check

**Code Style:**
- `cargo clippy -- -D warnings` must pass (zero warnings)
- `cargo fmt -- --check` must pass
- No `unwrap()` or `expect()` in domain/application layers (use `Result` or `Option` with proper error handling)
- Public APIs must have doc comments (`///` style)

**Error Handling:**
- Domain errors use `thiserror` crate for custom error types
- No panics in domain code - propagate errors up

**Comments:**
- Prefer self-documenting code
- Document *why*, not *what*
- Use TODO comments sparingly, create issues instead

---

### 5. Makefile Commands

Run `make help` to see all available commands.

---

### 6. Development Workflow

**Branch Strategy:**
- `main` - always stable, protected
- Feature branches: `feature/<feature-name>`
- Fix branches: `fix/<issue-description>`

**Commit Convention:**
```
<type>(<scope>): <description>

Types: feat, fix, refactor, test, docs, style, chore
```

**Pre-Commit Requirements:**
- `make ci` must pass
- All new code must have tests
- No commented-out code

---

### 7. AI Agent Guidelines

When developing for this project:

1. **Always read AGENTS.md first** to understand architecture and conventions

2. **Follow TDD strictly:**
   - Write test file first
   - Implement minimal code to pass
   - Refactor if needed

3. **Run checks after changes:**
   - `make check` after code changes
   - `make test` after implementing features
   - `make ci` before considering work complete

4. **Architecture decisions:**
   - New features go in `domain/` or `application/`
   - Bevy-specific code goes in `adapters/`
   - Keep domain independent of infrastructure

5. **Colocated tests:** Create `foo_test.rs` alongside `foo.rs`
