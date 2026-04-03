# Rust TUI Todo Application

## Project Overview
A terminal-based todo/task tracking application built with Rust, using ratatui for the UI and crossterm for terminal handling.

## Technology Stack
- **Language**: Rust
- **TUI Framework**: ratatui (formerly tui-rs)
- **Terminal Backend**: crossterm
- **Serialization**: serde + serde_json (for task persistence)

## Project Structure
```
src/
├── main.rs          # Application entry point
├── app.rs           # Application state and logic
├── ui.rs            # UI rendering
└── task.rs          # Task data structures
```

## Key Features
- Add new tasks
- Mark tasks as complete/incomplete
- Delete tasks
- Navigate with keyboard (j/k or arrow keys)
- Persistent storage (JSON file)

## Keyboard Shortcuts
- `a` - Add new task
- `Enter` / `Space` - Toggle task completion
- `d` / `Delete` - Delete selected task
- `j` / `↓` - Move down
- `k` / `↑` - Move up
- `q` / `Esc` - Quit application

## Development Commands
```bash
cargo build          # Build the project
cargo run            # Run the application
cargo test           # Run tests
cargo clippy         # Run linter
```
