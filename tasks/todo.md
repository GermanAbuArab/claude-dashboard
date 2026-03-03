# Claude Code TUI Dashboard — Plan

## Goal
Terminal UI dashboard to monitor all running Claude Code sessions in real time:
active sessions, current task, context usage, and historical usage stats.

## Tech Stack
- **Rust** (stable, 1.93+) — chosen over Node.js for native TUI performance
- **ratatui** 0.29 + **crossterm** 0.28 — TUI widgets + terminal backend
- **notify** 6 — file watching
- **chrono** 0.4 — date/time
- **serde + serde_json** — JSON parsing
- Tests: built-in `#[test]` + tempfile
- CI: GitHub Actions (fmt + clippy + test + build)

---

## Data Sources

| UI Panel | Data File(s) |
|---|---|
| Active Sessions | `ps aux` + `lsof -p PID` + `~/.claude/projects/**/*.jsonl` mtime |
| Current Task | `~/.claude/tasks/[sessionId]/*.json` |
| Context gauge | `/tmp/claude-ctx-[sessionId].json` (ephemeral, written by hooks mid-prompt) |
| 7-day sparkline | `~/.claude/stats-cache.json` → `dailyActivity[]` |
| Token bar | `~/.claude/stats-cache.json` → `modelUsage` |

### Key Pitfalls (resolved)
1. `~/.claude/todos/` files are always `[]` — use `~/.claude/tasks/` instead ✓
2. IDE lock file PIDs are IntelliJ's PID, not Claude's — detect via `ps aux | grep claude` ✓
3. Context files are ephemeral (exist only mid-prompt) — show "N/A" when absent ✓
4. Path spaces encode to `-` (e.g. `Claude Dashboard` → `-Users-...-Claude-Dashboard`) ✓
5. Stats cache is one day behind — read `history.jsonl` tail for today's activity count ✓

---

## Project Structure

```
Cargo.toml
src/
  main.rs              # entry point, event loop
  app.rs               # App state
  watcher.rs           # notify file watcher (background thread)
  data/
    mod.rs
    sessions.rs        # detect active sessions (ps + lsof + jsonl)
    tasks.rs           # read ~/.claude/tasks/[sessionId]/*.json
    context.rs         # read /tmp/claude-ctx-[sessionId].json
    stats.rs           # read stats-cache.json
  ui/
    mod.rs             # top-level draw function
    panels/
      mod.rs
      header.rs        # title + clock
      sessions.rs      # sessions list with selection
      detail.rs        # session detail + task list
      context.rs       # context gauge
      sparkline.rs     # 7-day activity sparkline (2 series)
      tokens.rs        # token bar chart
  utils/
    mod.rs
    path_encoder.rs    # workspace path <-> project dir name
    format.rs          # number/date formatting helpers
.github/
  workflows/
    ci.yml             # fmt + clippy + test + build on every push
```

---

## Implementation Tasks

- [x] **1. Bootstrap** — `Cargo.toml`, `.gitignore`, deps installed
- [x] **2. Utils** — `src/utils/path_encoder.rs`, `src/utils/format.rs`
- [x] **3. Data: sessions** — `src/data/sessions.rs` (ps + lsof + jsonl mtime)
- [x] **4. Data: tasks** — `src/data/tasks.rs`
- [x] **5. Data: context** — `src/data/context.rs`
- [x] **6. Data: stats** — `src/data/stats.rs`
- [x] **7. Watcher** — `src/watcher.rs` (notify, debounced, background thread)
- [x] **8. UI layout** — `src/ui/mod.rs`
- [x] **9. UI panels** — header, sessions, detail, context, sparkline, tokens
- [x] **10. App state** — `src/app.rs` (keybinds: j/k/↑↓/q/r/Tab/Esc)
- [x] **11. Entry point** — `src/main.rs` (terminal setup + event loop)
- [x] **12. Tests** — 13 unit tests across 4 modules, all passing
- [x] **13. CI** — `.github/workflows/ci.yml` (fmt + clippy + test + build)

---

## How to Run

```bash
# Install Rust if needed:
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
source ~/.cargo/env

cargo build          # debug build
cargo run            # launch dashboard
cargo build --release && ./target/release/claude-dashboard  # optimised
cargo test           # run 13 unit tests
cargo clippy         # lint
```

---

## Keybinds
| Key | Action |
|-----|--------|
| `q` / `Esc` | Quit |
| `j` / `↓` | Select next session |
| `k` / `↑` | Select previous session |
| `Tab` | Select next session |
| `r` | Force refresh |

---

## Verification Checklist
- [x] `cargo build` — clean, zero warnings
- [x] `cargo clippy -- -D warnings` — passes
- [x] `cargo fmt --check` — passes
- [x] `cargo test` — 13/13 pass
- [x] GitHub Actions CI workflow present
- [ ] `cargo run` renders dashboard (requires TTY)
- [ ] Active Claude sessions appear in sessions table
- [ ] `q` exits cleanly

---

## Review
All implementation tasks complete. The project:
- Compiles cleanly with `cargo build` (zero warnings, zero clippy errors)
- All 13 unit tests pass
- CI workflow covers fmt + clippy + test + build
- Binary is at `target/debug/claude-dashboard`
