# Archon: Delivery overview

**Layer:** 006, Delivery
**Status:** Draft

This layer sets the order in which Archon is built. It holds a first experiment that tests the central assumption before any of the system exists, and a sequence of milestones that build the components of layer 005 one at a time. Each milestone has a goal and acceptance criteria, and the next milestone begins only once the criteria of the one before it are met. This is the rule that principle 16 sets for changes to agents' knowledge, applied to Archon's own delivery.

| File | What it covers |
|---|---|
| `overview.md` | The shape of the delivery, and how a milestone is written and passed. |
| `experiment.md` | The first experiment, which tests the central assumption by hand. |
| `milestones.md` | The milestones that build the system, each with its goal, contents, and acceptance criteria. |

---

## Shape of the delivery

| Milestone | Subject | Platforms |
|---|---|---|
| **0** | The first experiment | Claude Code |
| **1** | Foundation: storage, runtime host, and model access | |
| **2** | Collect | Claude Code |
| **3** | Link | Claude Code |
| **4** | Analyze | Claude Code |
| **5** | Approve and the user surface | Claude Code |
| **6** | Exposure | Claude Code |
| **7** | Measurement | Claude Code |
| **8** | Codex and Cursor | Codex, Cursor |

Milestones 1 through 7 follow the order in which the components build on one another (principle 19), so every milestone builds only on components that earlier milestones finished. Claude Code is the one platform until milestone 8, which adds the other two platforms that layer 004 requires (PLT-1).

No milestone carries a date, a duration, or an effort estimate.

## How a milestone is written

Each milestone states a goal in one or two sentences, the components or parts of components it delivers, and its acceptance criteria. The criteria are of two kinds.

- **Technical requirements.** The milestone lists the layer 005 technical requirements it delivers, and every acceptance criterion of each one passes. A criterion that can be checked only against a component of a later milestone is listed in that milestone.
- **End-to-end check.** The milestone states one check that runs against real Claude Code sessions from the user's own projects, and the check passes.

A milestone adds no requirement and no design. Its criteria cite the requirements of layer 005 and add nothing to them.

## How a milestone is passed

A milestone is passed when every acceptance criterion in it passes. The criteria of earlier milestones keep passing after later ones are built. A milestone that breaks an earlier criterion is not passed.
