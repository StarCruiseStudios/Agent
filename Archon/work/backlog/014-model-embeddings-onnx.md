# 014: Local embeddings through the ONNX Runtime

| Field | Value |
|---|---|
| Milestone | 1 |
| Crates | `archon-model-access` |
| Requirements | MDA-1 (second criterion), STO-6 (third criterion, labels) |
| Depends on | 013 |
| Created | 2026-12-10 |
| Started | |
| Completed | |

## Task

Add the embedding provider: local ONNX models run through the ONNX Runtime, with every embedding labeled with its model.

## Implementation details

Read the "Embedding models" section of `../ideas/dream/005-design/model-access.md`.

- Embedding models are ONNX files kept in the data directory. Each embedding is labeled with the model's name and a hash of its file.
- Embedding calls never leave the machine, and their input is not scanned for secrets.
- Tests use a small model kept as a fixture, or one built in the test, so no test downloads anything.

## Open questions

- Which embedding model is the default, and how the user gets it into the data directory, are not in the design. Ask.

## Acceptance criteria

- [ ] MDA-1, second criterion: an embedding call runs with no network connection available.
- [ ] Every embedding carries the model's name and file hash, and two different model files give different labels.
- [ ] A missing or invalid model file is returned as a typed failure.

## Progress

Not started.

## Handoff

Not started.
