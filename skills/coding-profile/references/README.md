# Coding conventions: guide for building instructions

These files are the source for writing instructions tailored to a role, language or framework. They are a reference to select from, not something to paste whole into an agent's context.

| File | Holds |
|---|---|
| [coding-conventions.md](coding-conventions.md) | General rules with pseudocode examples |
| [csharp.md](csharp.md) | C# differences and further definition (`CS` rules) |
| [kotlin.md](kotlin.md) | Kotlin differences and further definition (`KT` rules) |

Context files, to add when the target matches. They are **mostly proposals**:

| File | Use for | IDs | Status |
|---|---|---|---|
| [android.md](android.md) | Android apps | `AN` | Proposed, except rules marked confirmed |
| [kotlin-dsl.md](kotlin-dsl.md) | Designing Kotlin DSLs | `DSL` | Proposed |
| [library-authoring.md](library-authoring.md) | Published libraries | `LIB` | Proposed, except rules marked confirmed |
| [roslyn-source-generators.md](roslyn-source-generators.md) | Source generators | `RSG` | Proposed, except rules marked confirmed |
| [testing.md](testing.md) | Test writing and review | `TS` | TS1–TS8 confirmed, rest proposed |
| [monogame.md](monogame.md) | MonoGame games and engines | `MG` | Proposed, except rules marked confirmed |

When using a proposed rule, say it is proposed: don't present it as the developer's.

## Intent behind the rules

A summary to guide judgment. It adds no rules.

- Meaning lives in types.
- Expected failure is visible in signatures.
- Dependencies are visible in constructors and point one way.
- Data is immutable unless there is a reason otherwise.
- Contracts are small; implementations are hidden.
- Tests prove behavior, not coverage.

## Building tailored instructions

1. **Describe the target:** role (such as implementer, reviewer or test writer), language, framework, and whether it is a library or an application.
2. **Select rules** from the index. Always take `all`. Add the tags that fit:

   | Target | Add tags |
   |---|---|
   | Library | library, architecture |
   | Application | application, architecture |
   | UI work | ui, async |
   | Services, networking | async, logging, security, network |
   | Data layer | persistence |
   | Compiler, parser or generator | processing |
   | Test writer | test |
   | Reviewer | every tag the code under review touches, plus the review checklist (section 21) |

   Add `framework` whenever a framework creates your classes. Implementers also need `test`, `build` and `security`.
3. **Apply the language file.** Where a `CS` or `KT` rule makes a general rule concrete, use the language rule and its example in place of the pseudocode.
4. **Add matching context files,** keeping their confirmed and proposed status.
5. **Adapt to the framework.** Rules still apply unless the framework cannot support them (6.3). Say which rule is relaxed and why.
6. **Write the instructions:** short imperative statements, the rule ID after each, and an example only where the rule is easy to misread. Never copy pseudocode into language-specific instructions.
7. **Include the standing instruction:** apply the rules to new and changed code; where existing code differs, follow the rules and don't rewrite unrelated code to match.

## Strength

| Strength | Meaning | In instructions |
|---|---|---|
| must | Don't break it without asking | "Always", "never" |
| default | Follow it unless there is a clear reason, and state the reason | "Prefer", or a plain imperative |
| aim | A direction, judged case by case | "Aim to" |
| allowed, exception | Permission, not an obligation | "You may" |

Strength levels and tags were assigned while writing this guide and have not been reviewed by the developer.

## When rules don't settle a question

- **Not covered:** don't invent a convention and present it as the developer's. Follow the target repository's practice, then the language's, and say that you did.
- **Two rules pull apart:** the narrower one wins (framework exception, then context file, then language file, then general), but a proposed rule never overrides a confirmed one. If that doesn't settle it, ask.
- **Not yet decided:** commit messages, agent working habits, third-party dependencies, and build tooling. API versioning, deprecation and testing levels have proposals only (LIB9, LIB10, TS10–TS12).
- **Language or framework without a file:** use the general rules and mark every language-specific choice as a proposal.

## What is the developer's and what is elaboration

The rules were stated or accepted by the developer. Treat these as elaboration that may be changed: all examples; the C# `Result` shape (CS5); the language details in CS8, CS9, CS23 and KT6; and the explanatory second sentences in 8.2, 8.3 and 10.1. No C# or Kotlin example has been compiled.

## Worked example

Target: implementer, Kotlin, Android application, UI work.

```markdown
# Android UI instructions

Apply to new and changed code; don't rewrite unrelated code.

- Expose one immutable state as a StateFlow; only the view model updates it. (20.1, KT24)
- Always send UI events through one queue with one consumer. (20.3, KT24)
- Call operations from view models, never repositories. (11.9, 20.2)
- Never hold a Context in a view model. (20.4)
- Inject through the constructor; field injection only in classes Android creates. (6.1, 6.3, KT11)
- Return expected failures as Result<T, E>. (1.2, 1.3, KT3)
- Let CancellationException propagate. (12.3, KT13)
```

This is shortened; a real set would also carry the selected `all`, `test`, `build` and `security` rules.

## Adding an instruction file

1. **Check it's needed.** Add a file only for rules specific to a language, framework or kind of work. A rule that holds everywhere belongs in [coding-conventions.md](coding-conventions.md).
2. **Gather material.** Read the developer's code for the area. Where it conflicts with confirmed rules, the rules win. With no code, start from the developer's answers and standard practice. Treat source repositories as read-only.
3. **Draft only what differs or needs more definition.** Don't repeat general rules; cite their IDs.
4. **Use the common format:** a status line at the top, a new ID prefix, one rule per ID with an example where it helps, and open questions at the end.
5. **Review with the developer.** Everything starts as proposed. Mark a rule confirmed only when the developer accepts it, and never infer acceptance from the code.
6. **Promote what generalizes.** Move a rule that applies everywhere to the general file and add it to the rule index.
7. **Register the file** in this guide: the file table, and when an agent should use it.
8. **Check it:** links work, IDs run in sequence, nothing contradicts a confirmed rule, and examples follow the rules. Compile the examples if you can, and say if you couldn't.
9. **Try it.** Have an agent build instructions from it and do a small task, then fix whatever it had to guess.

Keep IDs stable once instructions cite them: retire a rule rather than renumbering the others.

## Rule index

| ID | Rule | Tags | Strength |
|---|---|---|---|
| 1.1 | Exceptions are exceptional | all | must |
| 1.2 | Known, handleable failures are results | all | must |
| 1.3 | One shared Result<T,E> with typed errors | all | default |
| 1.4 | Express absence by meaning; no Optional | all | default |
| 2.1 | Type by meaning | all | must |
| 2.2 | A type needs a rule, behavior or distinct meaning | all | must |
| 2.3 | Type to hide a unit or representation | all | default |
| 2.4 | "Nothing" as a case when it behaves like a variant | all | default |
| 2.5 | Name actionable failure kinds | all | default |
| 2.6 | Group values that travel together | all | default |
| 2.7 | Builder for multi-step construction | all | default |
| 2.8 | Equality and readable string on values | all | default |
| 3.1 | Single constructor | all | must |
| 3.2 | Constructor never throws | all | must |
| 3.3 | Value types for guarantees, when practical | all | default |
| 3.4 | Private constructor plus factories when needed | all | default |
| 4.1 | Intrinsic behavior on the type | all | default |
| 4.2 | Interpretations outside the type | all | default |
| 5.1 | Interfaces for services and contracts | all | default |
| 5.2 | Narrow interfaces | all | default |
| 5.3 | Named instances over subclasses for configuration | all | default |
| 6.1 | Constructor injection only | all | must |
| 6.2 | No static instances or service locators | all | must |
| 6.3 | Use framework injection where inversion is unsupported | framework | exception |
| 6.4 | Static entry point permitted | library | allowed |
| 7.1 | Given/When/Then | test | must |
| 7.2 | KhaosTest or Phx.Test DSL when available | test | default |
| 7.3 | Otherwise comment the sections | test | default |
| 7.4 | Test all behavior and edge cases | test | must |
| 7.5 | Tests catch behavior changes | test | aim |
| 7.6 | Table-driven cases | test | default |
| 7.7 | Shared contract tests | test | default |
| 7.8 | Mocking library for doubles | test | default |
| 8.1 | Short functions | all | aim |
| 8.2 | One main type per file | all | default |
| 8.3 | Separate read-only and mutable contracts | all | default |
| 8.4 | Hide implementation types | all | default |
| 8.5 | Immutable data | all | default |
| 8.6 | Closed hierarchies for fixed alternatives | all | default |
| 8.7 | Folders match namespaces | all | default |
| 9.1 | Repository naming | persistence | default |
| 9.2 | Operation naming | application | default |
| 9.3 | Factory naming | all | default |
| 9.4 | Builder naming | all | default |
| 9.5 | Visitor naming | all | default |
| 9.6 | Transformer/Mapper naming | all | default |
| 9.7 | Service naming | all | default |
| 9.8 | No vague names | all | default |
| 10.1 | Document public contracts | library | must |
| 11.1 | What a module is | architecture | default |
| 11.2 | One-way dependencies, no cycles | architecture | must |
| 11.3 | Split contract module only for multiple implementations | architecture | default |
| 11.4 | Public API surface | architecture, library | default |
| 11.5 | No third-party types in contracts | architecture | must |
| 11.6 | Packages by concept | library | default |
| 11.7 | Packages by layer, then feature | application | default |
| 11.8 | Layers depend inward | architecture | default |
| 11.9 | Operations layer | application, ui | default |
| 11.10 | Adapters convert at the edge | architecture, persistence | default |
| 11.11 | Pipelines of stages | processing | default |
| 11.12 | Stage models follow meaning | processing | default |
| 12.1 | I/O is async | async | default |
| 12.2 | No blocking on async work | async | must |
| 12.3 | Propagate cancellation | async | must |
| 12.4 | Owned background tasks | async | must |
| 12.5 | Inject schedulers and clocks | async, test | default |
| 12.6 | Avoid shared mutable state | async | default |
| 12.7 | Document and test thread safety | async | default |
| 12.8 | Streams for changing data | async | default |
| 13.1 | Inject loggers behind an interface | logging | default |
| 13.2 | Child logger at logical boundaries | logging | default |
| 13.3 | Log state changes and boundaries | logging | default |
| 13.4 | Log a failure once | logging | default |
| 13.5 | Error level only for the unexpected | logging | default |
| 13.6 | No secrets or personal data in logs | logging, security | must |
| 14.1 | Nullability checks on | build | default |
| 14.2 | Linter findings fail the build | build | default |
| 14.3 | Narrow, explained suppressions | build | default |
| 14.4 | Shared build settings | build | default |
| 15.1 | Separate wire, storage and domain types | persistence, network | default |
| 15.2 | Tested migration per schema change | persistence | must |
| 15.3 | Never edit a released migration | persistence | must |
| 16.1 | Creator disposes | all | must |
| 16.2 | Scoped disposal | all | default |
| 17.1 | Parse outside input at the edge | security | must |
| 17.2 | Secrets never in source | security | must |
| 18.1 | Comments explain why | all | default |
| 18.2 | Few inline comments, descriptive names | all | default |
| 18.3 | Informative TODOs | all | default |
| 18.4 | No commented-out code | all | must |
| 19.1 | Clear first, measure | performance | default |
| 19.2 | Explain non-obvious optimizations | performance | default |
| 20.1 | One immutable state object | ui | default |
| 20.2 | Events in, state out, logic in operations | ui | default |
| 20.3 | Queue all UI events | ui | must |
| 20.4 | No framework objects in view models | ui | default |
