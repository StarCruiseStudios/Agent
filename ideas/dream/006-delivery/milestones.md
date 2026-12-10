# Archon: Milestones

**Layer:** 006, Delivery
**Status:** Draft

This file defines milestones 1 through 8. Each one lists its goal, what it delivers, and its acceptance criteria, as [the overview](overview.md) describes. Technical requirements are those of layer 005, and each one is passed when all of its acceptance criteria pass. Where a milestone names single criteria of a requirement, it names them by their order under that requirement.

---

## Milestone 1: Foundation

**Goal.** Storage, the runtime host, and the model gateway exist, so that every step can be built on them.

**Delivers.** The [storage interface](../005-design/storage.md), the [runtime host](../005-design/runtime.md), and the [model gateway](../005-design/model-access.md).

**Acceptance criteria.**

- STO-1, STO-2, STO-4, STO-5, and STO-7 through STO-10 pass.
- The first criterion of STO-3 and the third criterion of STO-6 pass.
- RUN-1, RUN-3, and RUN-4 pass.
- The second criterion of RUN-2 passes.
- MDA-1 through MDA-3 pass.
- The first criterion of MDA-4 and the first criterion of MDA-5 pass.
- End-to-end check: the service starts and stops, a namespace is written and read through the interface with no network connection, and a registered model call is made and recorded through the gateway.

## Milestone 2: Collect

**Goal.** Archon records the facts of the user's real Claude Code sessions and of the code bases they work in.

**Delivers.** [Collect](../005-design/collect.md) with the Claude Code adapter, hooks, repository snapshots, existing-knowledge capture, user-input intake, and checks.

**Acceptance criteria.**

- CLD-1 through CLD-6 pass for Claude Code, including its subagents.
- The second criterion of STO-3, the first criterion of RUN-2, and the second criterion of MDA-5 pass.
- RUN-5 passes.
- End-to-end check: the sessions of one real project, including a session that was running while the service was stopped, are recorded once each, and the start state of each session after the hooks were installed can be recovered.

## Milestone 3: Link

**Goal.** Archon derives associations between the recorded sessions, code bases, and existing knowledge.

**Delivers.** [Link](../005-design/link.md) with its linkers, shapes of association, content index, and fuzzy method.

**Acceptance criteria.**

- LKD-1 through LKD-6 pass.
- The first criterion of STO-6 passes.
- End-to-end check: dropping Link's namespace and rebuilding it from Collect's yields the same associations on the recorded sessions of milestone 2.

## Milestone 4: Analyze

**Goal.** Archon derives claims, findings, questions, and drafted proposals from the associated record.

**Delivers.** [Analyze](../005-design/analyze.md) with its dependency index, detectors, investigation, holds-up check, questions, and proposal drafting.

**Acceptance criteria.**

- AZD-1 through AZD-7 pass.
- The second criterion of STO-6 and the second criterion of MDA-4 pass.
- End-to-end check: on the recorded sessions of milestone 2, Analyze drafts at least one proposed change that cites evidence, and every citation in it resolves.

## Milestone 5: Approve and the user surface

**Goal.** The user decides on changes, answers questions, and gives notes, and Archon holds the decisions and versions.

**Delivers.** [Approve](../005-design/approve.md) and the [desktop app](../005-design/user-surface.md).

**Acceptance criteria.**

- APD-1 through APD-5 pass.
- USD-1 through USD-4 pass.
- End-to-end check: the user approves a drafted change and rolls it back from the desktop app, and each decision and each version appears in the history.

## Milestone 6: Exposure

**Goal.** Claude Code agents load approved outputs directly.

**Delivers.** [Exposure](../005-design/exposure.md) for Claude Code, including its managed files, published-outputs directory, and MCP server.

**Acceptance criteria.**

- EXD-1 through EXD-6 pass for Claude Code.
- End-to-end check: a change approved in milestone 5 reaches a new Claude Code session in a project its scope covers and no session in a project it does not cover.

## Milestone 7: Measurement

**Goal.** Archon measures the effect of a change by replay and by comparison after publication.

**Delivers.** [Measurement](../005-design/measurement.md) for Claude Code.

**Acceptance criteria.**

- MSD-1 through MSD-4 pass for Claude Code.
- End-to-end check: a replay of comparable past tasks in two arms runs for a drafted change, and its measurement appears beside the change when it is offered for a decision.

## Milestone 8: Codex and Cursor

**Goal.** Archon learns from and serves Codex and Cursor as it does Claude Code.

**Delivers.** Adapters and hooks for Codex and Cursor in Collect, exposure to both in Exposure, and replay on both in Measurement.

**Acceptance criteria.**

- CLD-1 through CLD-6 pass for Codex and Cursor, including their subagents.
- EXD-1 through EXD-6 pass for Codex and Cursor.
- MSD-1 through MSD-4 pass for Codex and Cursor.
- Adding the two platforms changes no code in Link, Analyze, or Approve (PLT-2).
- End-to-end check: one published output reaches a new session on each of the three platforms in the same project, with the same current version.
