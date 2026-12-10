# Work tracking

Every piece of work in this workspace is a task, and every task is one Markdown file in one of three folders.

| Folder | Holds |
|---|---|
| `backlog/` | Tasks that have not been started. |
| `in-progress/` | Tasks an agent has started and not finished. |
| `done/` | Finished tasks, kept as the history of the work. |

A task file is the whole record of its task. An agent in a new session can pick up an in-progress task from its file alone, without the conversation that started it.

## Naming

A task file is named `NNN-short-name.md`, such as `004-storage-namespaces-and-handles.md`. `NNN` is a three-digit number that gives the order the tasks were created. A new task takes the highest number in any of the three folders plus one. A number is never reused or changed, and a file keeps its name when it moves between folders, so other tasks can refer to it by number.

## Lifecycle

1. **Creating a task.** Copy the template below into `backlog/` with the next number. Fill in the header, the task, the implementation details, and the acceptance criteria. Ask the user before adding a task that the design and the current milestone do not already call for.
2. **Starting a task.** A backlog task can be started when every task in its **Depends on** field is in `done/` and its milestone is the current one in `../docs/status.md` or it has none, as tooling tasks do. Unless the user names a task, start the lowest-numbered task that can be started. Move the file to `in-progress/` (use `git mv` once it is tracked), set **Started** to the date, and add the first progress entry.
3. **Working on a task.** Keep the file current as the work goes (see below).
4. **Finishing a task.** A task is done when every acceptance criterion is checked and the checks in `../AGENTS.md` pass. Set **Completed** to the date, write a last progress entry that says what was delivered, clear the handoff section down to anything a later task needs to know, and move the file to `done/`. Update `../docs/status.md` for every technical requirement whose criteria now all pass.

A task that turns out to need splitting keeps its number for the part being worked on, and each new part becomes a new backlog task with the next number. A task that is dropped moves to `done/` with **Completed** set and a last progress entry that says it was dropped and why.

## Keeping an in-progress task current

Update the task file at the end of each main chunk of work, before starting the next chunk, and always before ending a session. A main chunk is a piece of work that leaves something usable behind, such as a type and its tests, an engine passing the contract suite, or a decision from the user. Individual edits are not recorded.

- **Progress** gets one dated entry per chunk: what was done, which files it touched, and which acceptance criteria it checked off.
- **Handoff** is rewritten, not appended, so it always describes the present: what state the code is in, the next step, anything half-finished, and any question waiting on the user. A new agent reads this section first.
- Check off each acceptance criterion as its test passes. Never check one off on a test that has not run.
- Record each decision the user makes in the task, and in `../docs/status.md` when it affects more than this task.

## Template

```markdown
# NNN: Title

| Field | Value |
|---|---|
| Milestone | The milestone this task belongs to, or "None" for tooling |
| Crates | The crates it changes |
| Requirements | The technical requirements it delivers, such as STO-3 |
| Depends on | The numbers of tasks that must be done first, or "None" |
| Created | YYYY-MM-DD |
| Started | |
| Completed | |

## Task

What the task delivers and why, in a few sentences.

## Implementation details

What the design says about this work, with the design files to read, and any choices already made.

## Open questions

Questions that must go to the user before or during the work. Remove each one once it is answered, and record the answer under Implementation details.

## Acceptance criteria

- [ ] Each criterion is a check that passes or fails, usually a test that names a requirement ID.

## Progress

Not started.

## Handoff

Not started.
```
