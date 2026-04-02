# AGENTS.md — Nous Chat Desktop

## Project Overview

Tauri v2 desktop app wrapping `https://chat.nousresearch.com/` with global hotkey (Option+Space / Alt+Space), system tray, auto-updater, and window persistence. Runs on macOS, Windows, and Linux.

**Stack**: Rust backend (Tauri v2) + vanilla HTML/CSS/JS frontend (single `index.html`) bundled via Vite. Package manager: Bun.

## Repository Structure

```
index.html                    # Entire frontend: HTML + CSS + JS
vite.config.ts                # Vite build config
package.json                  # Scripts and deps
src-tauri/
  Cargo.toml                  # Rust dependencies
  tauri.conf.json             # Tauri window/bundle/plugin config
  capabilities/default.json   # Tauri permissions
  src/
    main.rs                   # Binary entry point
    lib.rs                    # Main library: commands, tray, hotkey, window events
    tray.rs                   # Tray tooltip and notification helpers
    hotkey.rs                 # Platform-specific hotkey utilities
```

## Build Commands

```bash
# Development (Rust + frontend hot reload)
bun x tauri dev

# Production build
bun x tauri build

# Frontend only
bun x vite              # dev server (port 5173)
bun x vite build        # production frontend bundle

# Setup
bash setup.sh           # Validates Node.js, Rust, installs deps
```

## Testing

**Rust Tests:**
```bash
# Run all tests
cargo test --manifest-path src-tauri/Cargo.toml

# Run a single test by name
cargo test --manifest-path src-tauri/Cargo.toml test_name

# Run tests in a specific module
cargo test --manifest-path src-tauri/Cargo.toml module_name

# Run with output visible
cargo test --manifest-path src-tauri/Cargo.toml -- --nocapture
```

**Note:** No tests are currently configured. Add `#[cfg(test)]` modules in Rust source files when implementing tests.

## Linting & Formatting

**Rust:**
```bash
# Format code
cargo fmt --manifest-path src-tauri/Cargo.toml

# Check formatting without modifying
cargo fmt --manifest-path src-tauri/Cargo.toml -- --check

# Run Clippy linter
cargo clippy --manifest-path src-tauri/Cargo.toml

# Run Clippy with all features
cargo clippy --manifest-path src-tauri/Cargo.toml --all-features -- -D warnings
```

**Frontend:** No ESLint/Prettier configured. Match existing style in `index.html`.

## Code Style

### Frontend (`index.html`)

- **Structure**: Single file with HTML + CSS + JS in `<script type="module">` block
- **CSS**: CSS custom properties (`--bg`, `--panel`, `--accent`), dark theme only, no preprocessors
- **JavaScript**: ES modules, `async/await`, `const`/`let` (never `var`), camelCase, no TypeScript
- **HTML**: Semantic elements (`<header>`, `<main>`, `<section>`), BEM-ish naming (`.titlebar-main`)
- **Imports**: Use `@tauri-apps/api` — `invoke()` for IPC, `getCurrentWindow()` for window control

### Rust (`src-tauri/src/`)

- **Edition**: Rust 2021, MSRV 1.70
- **Naming**: `snake_case` for functions/variables, `PascalCase` for types
- **Commands**: Use `#[tauri::command]`, return `Result<T, String>`, convert errors with `.map_err(|e| e.to_string())`
- **Error Handling**: Commands use `Result<T, String>`. Non-critical UI helpers use `let _ =` to ignore results
- **Documentation**: Use `///` doc comments on all public commands and functions
- **Platform Conditionals**: Use `cfg!(target_os = "macos")` for platform-specific behavior
- **Module Structure**: `lib.rs` is main entry with `pub fn run()`. Import utility modules via `mod`
- **Deprecated APIs**: Use `#[allow(deprecated)]` where needed (e.g., `app.shell().open()`)

**Rust Imports Convention:**
```rust
// Standard library first
use std::sync::Arc;

// External crates
use tauri::{AppHandle, Manager};
use tokio::time::{sleep, Duration};
use serde::{Deserialize, Serialize};

// Internal modules
use crate::tray::setup_tray;
```

## Tauri Configuration

- **Window**: 1200x800 default (800x600 min), dark theme, overlay titlebar on macOS, `acceptFirstMouse: true`
- **CSP**: Configured for `https://chat.nousresearch.com/` with WSS support
- **Bundle targets**: app, dmg, msi, deb, appimage
- **Auto-updater**: Points to GitHub releases
- **Frontend dist**: `../dist`, dev URL: `http://localhost:5173`
- **Plugins**: global-shortcut, notification, updater, window-state, shell

## Key Commands (Tauri IPC)

| Command | Description |
|---------|-------------|
| `toggle_window` | Toggles window visibility and manages overlay focus |
| `show_window` | Shows and focuses the main window |
| `hide_window` | Hides the main window |
| `quit_app` | Quits the application |
| `open_chat_external` | Opens chat URL in default browser |

## Global Hotkey

- **macOS**: `Option+Space`
- **Windows/Linux**: `Alt+Space`
- Toggles window visibility via `toggle_window` command

## Important Notes

- Main URL (`CHAT_URL`) is a constant in `src-tauri/src/lib.rs`
- Window events (close, focus, blur) handled in `lib.rs` to manage overlay behavior
- System tray items: Show Window, Hide Window, Open in Browser, Quit
- Close button hides to tray instead of quitting
- Icon generation uses `generate-icons.sh` (requires ImageMagick)
