# Archon workspace

This workspace is the implementation of Archon, a system that records what AI coding agents do, analyzes that record across sessions and projects, and proposes evidence-backed changes to the memory, practices, and skills that agents load. Its design lives in a folder named `dream` for historical reasons. Use "Archon" in code, crate names, and documents, and never describe the system as dreaming, sleeping, or remembering.

These instructions govern all development in this workspace. Read [docs/architecture.md](docs/architecture.md) before changing code, [docs/status.md](docs/status.md) before starting work, so you know which milestone is current, and the task files in [work/in-progress/](work/in-progress/), so you know what is already under way.

## The design is the source of truth

Archon's design lives outside this workspace, in `../ideas/dream/` (the folder `ideas/dream` at the root of the Agent repository). Read it by that path. It is written in layers:

| Layer | Folder | What it gives the implementation |
|---|---|---|
| 001 | `001-abstract/` | The numbered principles. Every rule here and in the code must keep them. |
| 002 | `002-concepts/` | The meaning of every term: record, association, claim, finding, change, output, scope, origin, and the rest. |
| 003 | `003-process/` | The steps (Collect, Link, Analyze, Approve), exposure, lifecycles, and rollback. |
| 004 | `004-requirements/` | Requirements with IDs such as COL-2 and SEP-4. Status: Draft. |
| 005 | `005-design/` | The technical design, one file per component, with technical requirements such as STO-3 and CLD-1. |
| 006 | `006-delivery/` | The milestones, what each delivers, and its acceptance criteria. Status: Draft. |

- Before working on a component, read its file in `005-design/`, every layer 004 requirement it cites, and every principle those cite. Read `002-concepts/` for any term you are about to name in code.
- Never contradict the design. Code that would break a principle, a requirement, or a technical requirement is wrong, however convenient.
- Never fill a gap in the design with a guess. When a choice is visible outside one crate, ask the user first. This covers adding a technology, a process, a namespace, a model use, a job trigger, an IPC message, or a configuration setting, and any behavior a requirement does not settle. Choices inside one crate that no requirement constrains, such as private data structures and module layout, are yours to make.
- When the design seems wrong, ambiguous, or in conflict with itself, stop and ask the user. Do not work around it in code.
- Never edit `../ideas/dream/` as a side effect of code work. A design change is made only with the user's agreement, and it follows `../ideas/dream/AGENTS.md` and `../ideas/dream/voice.md`.
- Name things in code with the design's terms (record, event, association, claim, inference, finding, question, proposal, change, output, version, scope, origin, tag). Keep one term for one concept, and use the design's meaning for it.

## Delivery order

Work follows the milestones in `../ideas/dream/006-delivery/milestones.md`.

- Work only on the current milestone in [docs/status.md](docs/status.md). Do not build ahead into a later milestone's components, even partly.
- Milestone 0 is a manual experiment with no Archon code. Milestone 1 begins only once the user judges that its assumption holds, and the status file records that judgment.
- A milestone is passed when every acceptance criterion it lists, whether as a whole technical requirement or one by one, passes and its end-to-end check passes. The criteria of earlier milestones keep passing. A change that breaks an earlier criterion is not done.
- Update [docs/status.md](docs/status.md) whenever a technical requirement starts passing or a milestone changes state.

## Work tracking

All work is done as tasks in [work/](work/), and [work/README.md](work/README.md) defines the process and the task template. Each task is one file named `NNN-short-name.md`, where `NNN` is the order the task was created, and the file lives in `backlog/`, `in-progress/`, or `done/`.

- **Always work from a task.** Before changing code, find the task the work belongs to. When no task covers it, ask the user whether to add one, and create it in `backlog/` with the next number (the highest number in any of the three folders plus one). Never reuse or change a number.
- **Pick up in-progress tasks first.** At the start of a session, read every file in `work/in-progress/`. When one is yours to continue, read its Handoff section and carry on from there.
- **Starting a task.** Start a backlog task only when every task in its **Depends on** field is in `done/` and its milestone is the current one or it has none, as tooling tasks do. Unless the user names a task, start the lowest-numbered one that can be started. Move its file to `work/in-progress/`, set **Started**, and add the first progress entry.
- **Keep the in-progress file current.** After each main chunk of work, before the next one, and always before ending a session, add a dated entry under **Progress** and rewrite **Handoff** so that a new agent could continue from the file alone. A chunk is a piece of work that leaves something usable behind, such as a type and its tests or a decision from the user. Individual edits are not recorded.
- **Check off criteria honestly.** Check an acceptance criterion only when the test that proves it has run and passed.
- **Finishing a task.** When every acceptance criterion is checked and the checks below pass, set **Completed**, write a last progress entry, move the file to `work/done/`, and update [docs/status.md](docs/status.md).
- **Record decisions.** Write each answer the user gives into the task's Implementation details, and into [docs/status.md](docs/status.md) when it reaches beyond the task.

## Architecture rules

These rules come from principle 19 and the separation, storage, runtime, and model access requirements. Each one is a must.

- **Crates depend only downward.** A crate may depend only on the crates the table in [docs/architecture.md](docs/architecture.md#crate-dependencies) allows. Cargo rejects cycles but accepts an upward or sideways edge, so check every new `archon-*` dependency against that table. `tools/architecture-check` enforces the table in `cargo test --workspace`, along with the engine, network, and Collect limits that its dependency lists show. Changing the table is a design question for the user.
- **Only `archon-storage` names a storage engine (STO-9).** No other crate depends on an engine library such as SQLite, LanceDB, or lance-graph, or writes a query in an engine's language.
- **A step writes only its own namespace and reads only namespaces beneath it (STO-4, SEP-2, SEP-4).** A higher step reaches a lower one only through the request queue or as new facts that Collect records.
- **Only the service process holds write handles (RUN-1).** The CLI, the hook command, the MCP server, and the desktop app open read handles only.
- **Never update or delete a stored row (STO-5), and never change a record file's bytes once written (STO-1).** A revision is a new row.
- **Only `archon-model-access` uses a model, starts a platform command line tool, or opens a network connection (MDA-1).** `archon-collect` never depends on `archon-model-access` (COL-6). Every model call names a registered use (MDA-2).
- **No content leaves the user's machine except through the model gateway, with secrets removed (DAT-1, DAT-2, MDA-3).** The service listens on no network port (RUN-4), and logs stay in the data directory.
- **User input arrives only from the desktop app's channel (USD-2).** No CLI command and no MCP tool decides, rolls back, answers, or gives a note.
- **Collect interprets nothing (COL-6, CLD-3).** Collect assigns only what a fact itself shows. Judgment belongs to Analyze.

## Coding conventions

These rules come from the developer's coding conventions (the `coding-profile` skill in the Agent repository) for an implementer working on a Rust application with a TypeScript front end. Rule numbers are given in parentheses. "Always" and "never" mark rules that are not broken without asking. A plain imperative or "prefer" marks a default: follow it, or state the reason for departing from it in the change. No Rust-specific conventions file exists, so every Rust-specific reading below is marked **proposed**. It is a proposal to the developer, not their confirmed rule.

Apply these rules to new and changed code. Where existing code differs, follow the rules, and do not rewrite unrelated code to match.

### Errors and types

- Panic only for a broken invariant or a programming error. Never panic for a failure a caller can expect (1.1).
- Return every known, handleable failure as `Result<T, E>` with a typed error enum that names each kind of failure a caller can act on (1.2, 1.3, 2.5). Proposed: one error enum per crate boundary, derived with `thiserror` (the crate is confirmed).
- Use `Option<T>` when a value is simply optional, `Result` when its absence is a failure, and an enum variant when "nothing" behaves like the other cases (1.4, 2.4). Proposed: `Option` is Rust's nullable type, so it is the allowed form under 1.4.
- Always type by meaning. Wrap IDs, positions, hashes, and other values that must not be mixed up in newtypes, such as `RecordId(u64)` rather than a bare `u64` (2.1). A newtype needs a rule, behavior, or distinct meaning to carry (2.2).
- Group values that travel together, hide units and representations behind types, and give value types `PartialEq`, `Eq`, and a readable `Display` where they are shown (2.3, 2.6, 2.8).
- Model a fixed set of alternatives as an enum (8.6). Prefer immutable data, and return a new value instead of changing one (8.5).

### Construction and dependencies

- Proposed reading of 3.1 and 3.2: each type has one `new` function, and `new` never panics. When construction validates or converts input, keep fields private and expose named constructors that return `Result` (3.4).
- Use a builder for construction that takes several steps (2.7).
- Always pass dependencies in through `new` (6.1). Never use `static` instances, global registries, `OnceLock` or `lazy_static` singletons, or service locators (6.2). Each binary's `main` is the composition root that builds everything and passes it in.
- Put a trait in front of every service and contract, even with one implementation, and keep traits narrow, one per capability a caller needs (5.1, 5.2). Values need no trait.
- Keep read-only and mutable contracts apart, and hand out the read-only one unless the caller writes. Read handles and write handles are the model case (8.3).
- Vary behavior by configuration with named values of one type, not with a new type per variant (5.3).

### Structure and naming

- Keep functions short, and name the steps of anything longer (8.1).
- Keep one main type per file, named after it. Small types that serve only that type may share its file (8.2). Match module folders to module paths (8.7).
- Make the public API the traits, the types in their signatures, and an entry point. Everything else is `pub(crate)` or private (8.4, 11.4). Never put a third-party type in a public signature that another `archon-*` crate uses (11.5).
- Put behavior intrinsic to a type on the type, and interpretations of a type in functions outside it (4.1, 4.2).
- Structure multi-step processing as a pipeline of stages, with a new type when the data means something different at a stage (11.11, 11.12).
- Convert wire and storage types to domain types at the edge, and keep them separate (11.10, 15.1).
- Use `Repository`, `Operation`, `Factory`, `Builder`, `Visitor`, `Mapper`, and `Service` only with the meanings in 9.1 to 9.7. Never use vague names such as `Manager`, `Helper`, or `Util` (9.8).

### Async, resources, and security

- I/O is async on tokio, and pure computation stays synchronous (12.1). Never block on async work outside `main` or a test (12.2).
- Always pass cancellation through, and never turn it into a `Result` (12.3). Always give every spawned task an owner that can cancel and await it, with no fire-and-forget (12.4). Use `tokio_util::sync::CancellationToken` and `tokio::task::JoinSet` or `tokio_util::task::TaskTracker`.
- Inject clocks and schedulers through a trait so tests control time (12.5). Avoid shared mutable state, and where state must be shared, one type owns and guards it (12.6). Document and test thread safety wherever a contract promises it (12.7). Use streams for data that changes over time (12.8).
- Whoever creates a resource disposes of it, and a type that owns a resource releases it in `Drop` (16.1, 16.2).
- Always parse outside input into domain types at the edge (17.1). This covers platform transcripts, IPC messages, configuration, and model replies.
- Log through `tracing`, with spans at component boundaries as the child loggers of 13.2. Only each binary's `main` installs a subscriber. This is the one exception to 6.2 and to the injected logger of 13.1.
- Never put a secret in source or committed configuration (17.2). Never log a secret or personal data (13.6). Session content is personal data.
- Every change to a stored schema has a migration tested against data in the old shape, and a released migration is never edited (15.2, 15.3).

### Comments and documentation

- Document every public item. The workspace sets `missing_docs`, and lint runs fail on its warnings (10.1). A doc comment states purpose, contract, failures returned, units, and guarantees such as ordering, idempotence, and thread safety, and it never restates the name or the implementation. The `writing-doc-comments` skill in the Agent repository is the guide.
- Keep each crate's root doc (`//!`) naming its component, its design file, its requirement IDs, and its milestone.
- Comments explain why, not what, and inline comments are rare (18.1, 18.2). A TODO says what is missing and why (18.3). Never leave commented-out code (18.4).
- Write the clear version first, and measure before and after optimizing. A non-obvious optimization carries a comment with its reason (19.1, 19.2).

### Desktop front end

- The front end is TypeScript in strict mode. Keep `npm run typecheck` free of errors.
- Proposed: the view-model rules apply to every view (20.1 to 20.4). Each view exposes one immutable state object, sends events through one queue, and leaves logic to operations in the Rust back end.

## Testing

- Structure every test as Given, When, Then, marked with `// Given`, `// When`, and `// Then` comments, since neither KhaosTest nor `Phx.Test` exists for Rust (7.1, 7.3).
- Always test all behavior and every edge case, aiming for tests that fail when the behavior changes (7.4, 7.5). Line coverage is not the goal. Proposed (TS9): for each behavior, walk empty and absent; zero, one, and many; each boundary and one past it; duplicates; every enum variant; every error the signature can return; cancellation; and concurrent use where it is promised.
- Every acceptance criterion of a technical requirement has a test, and the test names the ID in its name or doc comment, such as `sto_3_inserting_a_present_identity_key_adds_nothing`. The test covers every case the criterion quantifies over, such as every namespace, every platform adapter, every engine, or every error path, and it fails when one is missed. A single example or happy path does not prove a criterion.
- Use table-driven cases for one behavior over many inputs (7.6). Share contract tests across implementations of a trait, such as every storage engine and every platform adapter (7.7).
- Use a mocking library for test doubles (7.8): `mockall`.
- Proposed (TS10 to TS16): unit tests mock only traits this workspace owns; integration tests run adapters against the real thing in a temporary directory, such as SQLite, Lance, `gix` on a fixture repository, and recorded transcript fixtures; unit tests use no real time, randomness, or network; tests are independent and run in any order; every bug fix starts with a test that fails without it; and a test is never disabled or weakened to make a change pass.
- Archon runs on Windows, Linux, and macOS. Put platform-specific code, such as named pipes and Unix domain sockets, behind `cfg` attributes, and test each branch on a platform that runs it. Say in the change which platforms were not tested.

## Third-party dependencies

The design names these technologies: tokio, `notify`, `gix`, SQLite, Lance through LanceDB, lance-graph, the ONNX Runtime, Tauri, the platforms' command line tools, MCP over stdio, and Docker or Podman. Ask the user before adding any third-party crate or npm package, including the specific crate that binds a named technology, such as which SQLite or ONNX Runtime crate. List each dependency's version once in `[workspace.dependencies]` in the root `Cargo.toml` (14.4). The crates listed there are agreed.

`lancedb` and `lance-graph` must resolve to the same Lance version, so never move one without the other.

## Checks before handing work back

Run these from the workspace root, and report any that fail or were not run.

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

For changes to the desktop front end, also run `npm run typecheck` and `npm run build` in `apps/desktop`. Plain `cargo build`, `cargo clippy`, and `cargo test` without `--workspace` skip the desktop crate, which builds Tauri. Suppress a lint only on the narrowest item, with `#[expect(lint, reason = "...")]` (14.3).

Before finishing, check the review list (21): no old names or references left after a move, no near-identical blocks, no stubs or unwired code beyond the crate scaffolds that wait for their milestone, and documentation that matches what the code does, including failures.

## Not decided yet

The user has not decided the following. Ask before choosing one.

- **The desktop front end's UI framework.** The scaffold uses plain TypeScript with Vite.
- **Commit messages and branching.** Follow the user's instructions when asked to commit.

## Keeping these documents current

Update this file, [README.md](README.md), and [docs/architecture.md](docs/architecture.md) whenever a crate, a binary, a crate dependency, a command, or a rule changes. Update [work/README.md](work/README.md) and the "Work tracking" section above together, so the two never disagree.
