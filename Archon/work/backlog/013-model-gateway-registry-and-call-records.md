# 013: Model gateway, registry of uses, and call records

| Field | Value |
|---|---|
| Milestone | 1 |
| Crates | `archon-model-access` |
| Requirements | MDA-2, MDA-4 (first criterion) |
| Depends on | 002, 009 |
| Created | 2026-12-10 |
| Started | |
| Completed | |

## Task

Build the core of the model gateway: the provider trait, the registry of uses declared in code, the refusal of unregistered calls, and the call record returned with every result.

## Implementation details

Read `../ideas/dream/005-design/model-access.md` in full, and MOD-1 and MOD-2 in `../ideas/dream/004-requirements/model-use.md`.

- **Kinds of call.** Embedding, judgment, and replay, each behind one provider trait, so adding a provider changes no caller.
- **Registry.** A use has a name, its kind, its purpose, the reason a cheaper method will not do the work, and its default model. Uses are declared in code. The configuration file can name a different model for a use. A call that names no registered use is refused.
- **Call record.** The use, the provider, the model as the provider reports it, the platform tool's version, the prompt's version, the parameters, the usage the provider reports, and the number of secrets removed. The caller stores it with the result in its own namespace.
- The listing behind `archon models uses` lives here. The CLI command is wired in task 018.
- MDA-4's second criterion, storing each inference with its call record, belongs to milestone 4.
- The providers arrive in tasks 014 (embedding) and 015 (judgment). Replay arrives with measurement in milestone 7.

## Open questions

- Milestone 1 needs at least one registered use for its end-to-end check. Which use is it, and for which purpose? Ask the user, since every use is visible outside the crate.

## Acceptance criteria

- [ ] MDA-2, first criterion: a call naming no registered use is refused for every kind of call, and no provider is reached.
- [ ] MDA-2, second criterion: registering a use with an empty reason fails.
- [ ] MDA-2, third criterion: one function lists every registered use with its reason.
- [ ] MDA-4, first criterion: every result for every kind of call comes with a call record holding every field listed above.
- [ ] A model named in the configuration replaces a use's default, and an unknown use named in the configuration is reported.

## Progress

Not started.

## Handoff

Not started.
