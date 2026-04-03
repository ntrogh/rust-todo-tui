# Rust TUI Todo Application

A beautiful terminal-based todo/task tracking application built with Rust.

![Rust](https://img.shields.io/badge/Rust-1.70%2B-orange)
![License](https://img.shields.io/badge/license-MIT-blue)

## Features

- ✅ Add new tasks
- ✅ Mark tasks as complete/incomplete
- ✅ Delete tasks
- ✅ Keyboard navigation (vim-style and arrow keys)
- ✅ Persistent storage (tasks saved to JSON file)
- ✅ Beautiful TUI with colors and styling

## Prerequisites

- [Rust](https://rustup.rs/) 1.70 or later

## Installation

1. Clone or download this repository
2. Build the project:

```bash
cargo build --release
```

3. Run the application:

```bash
cargo run --release
```

## Keyboard Shortcuts

| Key | Action |
|-----|--------|
| `a` | Add new task |
| `Enter` / `Space` | Toggle task completion |
| `d` / `Delete` | Delete selected task |
| `j` / `↓` | Move selection down |
| `k` / `↑` | Move selection up |
| `q` / `Esc` | Quit application |

### When adding a task:

| Key | Action |
|-----|--------|
| `Enter` | Save task |
| `Esc` | Cancel |

## Data Storage

Tasks are automatically saved to:
- **Windows**: `%LOCALAPPDATA%\rust-todo-tui\tasks.json`
- **macOS**: `~/Library/Application Support/rust-todo-tui/tasks.json`
- **Linux**: `~/.local/share/rust-todo-tui/tasks.json`

## Development

```bash
# Build debug version
cargo build

# Run with debug output
cargo run

# Run tests
cargo test

# Run linter
cargo clippy

# Format code
cargo fmt
```

## License

MIT License
