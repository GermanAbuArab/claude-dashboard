# Claude Dashboard

A terminal UI for monitoring active Claude Code sessions in real time. Built with Rust + Ratatui.

## What it shows

- All active Claude sessions (detected via `ps aux` + `lsof`)
- Status per session: working / waiting for input / paused
- Current task and task list (from `~/.claude/tasks/`)
- Session ID and PID

## Prerequisites

- [Rust](https://rustup.rs) (1.70+)
- macOS (uses `ps aux` and `lsof` for process detection)
- Claude Code CLI installed and in use

Install Rust if you don't have it:

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

## Setup

```bash
# Clone or copy the project
cd ~/proyectos
git clone <repo-url> "Claude Dashboard"
cd "Claude Dashboard"

# Build the release binary (do this once, or after pulling updates)
cargo build --release
```

## Running

```bash
# From inside the project directory
cargo run --release

# Or run the compiled binary directly (faster, no recompile)
./target/release/claude-dashboard
```

## Alias (optional)

Add this to your `~/.zshrc` or `~/.bashrc` for quick access from anywhere:

```bash
alias claude-vision='/Users/<your-username>/proyectos/Claude Dashboard/target/release/claude-dashboard'
```

Then reload your shell:

```bash
source ~/.zshrc
```

Now you can launch the dashboard from any terminal with:

```bash
claude-vision
```

> Note: run `cargo build --release` inside the project directory first to produce the binary.

## Keybindings

| Key | Action |
|-----|--------|
| `↑` / `k` | Select previous session |
| `↓` / `j` | Select next session |
| `Tab` | Cycle to next session |
| `r` | Force refresh |
| `q` | Quit |

## Session status indicators

| Color | Status | Meaning |
|-------|--------|---------|
| Green border | Working | Claude is actively writing (JSONL modified < 1s ago) |
| Yellow border | Waiting for input | Claude called a tool pending user action (permission prompt or question dialog) |
| Blue border | Paused | Claude finished its turn, no pending action |
| Gray border | Unknown | Inactive / no running process |

## How status is detected

1. **Working**: the session's `.jsonl` file was modified within the last second
2. **Waiting for input**: file is idle and the last `assistant` entry in the JSONL contains a `tool_use` block (either an `AskUserQuestion` dialog or a tool permission prompt awaiting approval)
3. **Paused**: file is idle and the last `assistant` entry contains only text — Claude finished its turn normally
