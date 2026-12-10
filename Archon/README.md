# Archon

Archon records what AI coding agents do, analyzes that record across sessions and projects, and proposes evidence-backed changes to the memory, practices, and skills that agents load. Nothing reaches an agent until a proposal is approved.

This workspace holds the implementation. The design lives in `../ideas/dream/` in the Agent repository, a folder named `dream` for historical reasons. The code is a scaffold: every crate and binary exists, and none has behavior yet.

## Layout

| Path | What it is |
|---|---|
| `crates/` | One library crate per component of the technical design: storage, runtime, IPC, model access, Collect, Link, Analyze, Approve, exposure, and measurement. |
| `apps/service` | `archon-service`, the long-running service and composition root. |
| `apps/cli` | `archon`, the command line. |
| `apps/hook` | `archon-hook`, the command that agent platforms run at points in a session. |
| `apps/mcp` | `archon-mcp`, the MCP server that agents start to read published outputs. |
| `apps/desktop` | The Tauri desktop app. The TypeScript front end is in `src/`, and the Rust back end is in `src-tauri/`. |
| `tools/architecture-check` | A test-only crate that fails `cargo test` when a crate breaks the dependency rules. |
| `docs/architecture.md` | How the design's components map onto crates and binaries, and which crates may depend on which. |
| `docs/status.md` | The current milestone and which technical requirements pass. |
| `work/` | The tasks, one file each, in `backlog/`, `in-progress/`, and `done/`. `work/README.md` defines the process. |
| `AGENTS.md` | The rules that govern development here. `CLAUDE.md` imports it. |

## Requirements

- Rust stable with clippy and rustfmt. `rust-toolchain.toml` selects them.
- `protoc`, the Protocol Buffers compiler, on `PATH`. Building Lance needs it.
- Node.js and npm, for the desktop front end.
- The Tauri prerequisites for the platform: WebView2 on Windows, WebKitGTK on Linux, and the Xcode command line tools on macOS.

## Building and checking

```sh
cargo build                                            # every crate and binary except the desktop app
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings  # includes the desktop app
cargo test --workspace
```

The desktop app:

```sh
cd apps/desktop
npm install
npm run typecheck
npm run tauri dev                                      # runs the app with the Vite dev server
```

## Design

Start with `../ideas/dream/001-abstract/abstract.md` and `principles.md`, then `../ideas/dream/005-design/overview.md` and `../ideas/dream/006-delivery/milestones.md`. `AGENTS.md` says how the design governs the code.
