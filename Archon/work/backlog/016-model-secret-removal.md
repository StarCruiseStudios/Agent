# 016: Secret removal

| Field | Value |
|---|---|
| Milestone | 1 |
| Crates | `archon-model-access` |
| Requirements | MDA-3 |
| Depends on | 013 |
| Created | 2026-12-10 |
| Started | |
| Completed | |

## Task

Scan every input to a judgment or replay provider for keys, tokens, passwords, and other credentials, and replace each one with a placeholder that names its kind.

## Implementation details

Read the "Secrets" section of `../ideas/dream/005-design/model-access.md`, and DAT-2 and DAT-3 in `../ideas/dream/004-requirements/data-handling.md`.

- Detection uses deterministic pattern and entropy rules, and never a model.
- Each secret found is replaced with a placeholder that names its kind, and the count goes into the call record.
- Only the input sent to the provider changes. The recorded content is never changed (principle 3).
- Embedding input is not scanned, because embeddings run on the machine.

## Open questions

- The set of secret kinds and the entropy threshold are not in the design. Propose a set and ask.

## Acceptance criteria

- [ ] MDA-3, first criterion: a table-driven test over every secret kind, at the start, middle, and end of an input and repeated within one input, shows that no detected secret reaches the provider.
- [ ] Table-driven negative cases, such as hashes in commit IDs and ordinary identifiers, show what the rules leave alone, as agreed with the user.
- [ ] MDA-3, second criterion: removing secrets leaves the source content unchanged.
- [ ] The call record's count matches the number of secrets replaced.
- [ ] Embedding calls pass through unscanned.

## Progress

Not started.

## Handoff

Not started.
