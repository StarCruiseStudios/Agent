# Architecture of the workspace

This file maps the components of Archon's technical design (`../ideas/dream/005-design/`) onto the crates and binaries of this workspace. The design decides what each component does. This file records only where each one lives in the code and which crates may depend on which.

## Components and crates

Each component in the design's overview is one library crate under `crates/`. Each crate's root doc names the same design file and requirement IDs.

| Crate | Component | Design file | Technical requirements | Builds on | Milestone |
|---|---|---|---|---|---|
| `archon-storage` | Storage interface | `storage.md` | STO-1 to STO-10 | | 1 |
| `archon-runtime` | Runtime host: job runner, request queue, configuration | `runtime.md` | RUN-1 to RUN-5 | | 1 |
| `archon-ipc` | Runtime host: local IPC, client and server sides | `runtime.md`, `user-surface.md` | RUN-4, USD-2 | | 1 |
| `archon-model-access` | Model gateway | `model-access.md` | MDA-1 to MDA-5 | | 1 |
| `archon-collect` | Collect | `collect.md` | CLD-1 to CLD-6 | Foundation | 2, 8 |
| `archon-link` | Link | `link.md` | LKD-1 to LKD-6 | Collect | 3 |
| `archon-analyze` | Analyze | `analyze.md` | AZD-1 to AZD-7 | Link, Collect | 4 |
| `archon-approve` | Approve | `approve.md` | APD-1 to APD-5 | Analyze, Collect | 5 |
| `archon-exposure` | Exposure | `exposure.md` | EXD-1 to EXD-6 | Approve, with the tags of work from Analyze and Collect | 6, 8 |
| `archon-measurement` | Measurement | `measurement.md` | MSD-1 to MSD-4 | Approve, Analyze, Link, Collect | 7, 8 |

The foundation is storage, the runtime host, and model access. The runtime host is split into two crates because local IPC has clients (the CLI, the hook command, and the desktop app) that need none of the job runner (rule 11.3).

## Processes and binaries

The design's runtime host names five kinds of process. Each one is a binary in `apps/`.

| Process | Package | Binary | Opens | Milestone |
|---|---|---|---|---|
| Service | `apps/service` | `archon-service` | Write handles for every namespace, through the components it composes | 1 |
| CLI | `apps/cli` | `archon` | Read handles only, and IPC to the service | 1 |
| Hook commands | `apps/hook` | `archon-hook` | The snapshot spool, and IPC to the service | 2 |
| Exposure process | `apps/mcp` | `archon-mcp` | Read handles only. Serves MCP over stdio. | 6 |
| Desktop app | `apps/desktop` | `archon-desktop` | Read handles only, and the desktop app's own IPC channel | 5 |

The service is the composition root. It builds every component, hands each one only the handles that STO-4 allows, and registers each component's jobs with the job runner.

The desktop app is a Tauri app. Its Rust back end is the workspace member `apps/desktop/src-tauri`, and its TypeScript front end is the npm package in `apps/desktop`.

## Crate dependencies

A crate may depend only on the `archon-*` crates marked for it below. This follows the "Builds on" column of the design's component table and principle 19. Cargo already rejects cycles, so the table exists to catch an edge that points up or sideways. An edge not marked here is a design question for the user.

| Crate | storage | runtime | ipc | model-access | collect | link | analyze | approve | exposure | measurement |
|---|---|---|---|---|---|---|---|---|---|---|
| `archon-storage` | | | | | | | | | | |
| `archon-runtime` | ✓ | | | | | | | | | |
| `archon-ipc` | | | | | | | | | | |
| `archon-model-access` | ✓ | ✓ | | | | | | | | |
| `archon-collect` | ✓ | ✓ | | never | | | | | | |
| `archon-link` | ✓ | ✓ | | ✓ | ✓ | | | | | |
| `archon-analyze` | ✓ | ✓ | | ✓ | ✓ | ✓ | | | | |
| `archon-approve` | ✓ | ✓ | | ✓ | ✓ | | ✓ | | | |
| `archon-exposure` | ✓ | ✓ | | ✓ | ✓ | | ✓ | ✓ | | |
| `archon-measurement` | ✓ | ✓ | | ✓ | ✓ | ✓ | ✓ | ✓ | | |
| `archon-service` | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| `archon-cli` | ✓ | ✓ | ✓ | ✓ | | | | | | |
| `archon-hook` | | | ✓ | | ✓ | | | | | |
| `archon-mcp` | ✓ | ✓ | | ✓ | | | | | ✓ | |
| `archon-desktop` | ✓ | | ✓ | | ✓ | ✓ | ✓ | ✓ | | ✓ |

A mark means the dependency is allowed, and the scaffold declares only those the design already shows a need for. `never` means the dependency is forbidden: Collect makes no model calls (COL-6, MDA-1). Every step may use storage, the runtime host, and model access, with that one exception, and no step uses `archon-ipc`. Approve and Exposure may not depend on `archon-link`, because neither builds on Link in the design.

These further limits hold inside the allowed edges:

- Only `archon-storage` depends on a storage engine library (STO-9).
- Only `archon-model-access` starts a platform command line tool or opens a network connection (MDA-1).
- `archon-runtime` and `archon-model-access` hold no knowledge of any step.
- The CLI uses model access only to list registered uses (`archon models uses`) and makes no model call.

### The check

`cargo test --workspace` enforces the table and the limits on engines, model and network access, and Collect, through the test-only crate `tools/architecture-check`. It reads every member's declared dependencies from `cargo metadata`, of every kind and for every target. The table is encoded once in its `src/rules.rs`, beside the lists of engine crates and of crates that open network connections or start processes, and a test fails when the encoded table and the one above differ. Add a crate to those lists when the workspace adopts it.

The check cannot see a process or a connection opened through the standard library or through a feature of a general crate such as tokio, and it does not check what `archon-runtime` and `archon-model-access` know about the steps. Review covers those.

## Namespaces

Each step owns one namespace, and so do Exposure, Measurement, and the runtime host (for its request queue). The namespace a component owns is the only one it is ever given a write handle for. All namespaces live under one Archon data directory on the user's machine. `../ideas/dream/005-design/storage.md` defines what each namespace holds.

`archon-storage` gives read handles by this table (`src/access_rules.rs`). The service opens `ServiceStorage`, which also gives write handles, and every other process opens `ReadOnlyStorage`, which cannot.

| Component | Reads |
|---|---|
| Collect, runtime host | Nothing beneath it |
| Link | Collect |
| Analyze | Link, Collect |
| Approve | Analyze, Collect |
| Exposure | Approve, Analyze, Collect |
| Measurement | Approve, Analyze, Link, Collect |
| User surface | Approve, Analyze, Measurement, Link, Collect |

No component reads the runtime host's namespace. Others reach the request queue and model usage through the runtime host.

## Points the design leaves to the implementation

The following are not settled by the design, and each one is asked of the user before it is chosen.

- Measurement renders managed files "by the same rules that Exposure uses". Sharing that code needs either an edge from `archon-measurement` to `archon-exposure` or a shared crate beneath both.
- The MCP server's search ranks by similarity, while embeddings are computed by the model gateway inside the service. How the exposure process obtains query embeddings is open.
- The hook command takes repository snapshots with Collect's code, which links Collect's dependencies into a short-lived process that must not delay the agent (RUN-5). Whether snapshot code moves behind a feature or into a smaller crate is open.
