---
name: coding-profile
description: Pull the developer's coding conventions that apply to a project and turn them into tailored instructions. Use when the user describes a project (role, language, framework, library or application) or gives a project path and wants the relevant coding rules, a coding profile, or instructions for implementing, reviewing or testing code in it.
---

# Coding profile

Selects the rules from `references/` that fit a project and writes them as short, tailored instructions. The method is defined in [references/README.md](references/README.md). Read it first; it holds the rule index, tag table, strength levels and precedence. This skill only says how to gather the target and run that method.

## Input

The user gives one of:

- **A description** of the project, such as "Kotlin Android app, UI work, implementer".
- **A project path.** Inspect it read-only to infer the target (below).
- **Both.** The description wins where they differ; say so.

## Step 1: Describe the target

Establish these. Infer from the path where possible; ask the user only for what you cannot infer and that changes the selection (usually the role).

| Item | How to infer from a path |
|---|---|
| Role | Not inferable. Ask if unstated: implementer, reviewer, test writer. Default to implementer and say so. |
| Language | File extensions and build files: `*.cs`/`*.csproj`/`*.sln` is C#; `*.kt`/`*.kts`/`build.gradle*` is Kotlin. |
| Library or application | Published package metadata (NuGet/Maven publishing config, public API surface) means library; an entry point, `AndroidManifest.xml` or a host/launcher means application. |
| Framework | Package references and plugins (Android, MonoGame, Roslyn `IIncrementalGenerator`, DI hosts, UI toolkits). |
| Kind of work | UI, services/networking, data layer, compiler/parser/generator, tests. |

Read only manifests, build files and a handful of representative sources. Never modify the project. Also read any repository instruction files (such as `CLAUDE.md`) so the output does not contradict the project's own practice.

## Step 2: Select rules

1. Read [references/README.md](references/README.md), "Building tailored instructions", and apply it as written. Always take every `all` rule, then add tags per its target table. Add `framework` when a framework creates the project's classes. Implementers also take `test`, `build` and `security`.
2. Read [references/coding-conventions.md](references/coding-conventions.md) for the selected rule IDs only. Do not paste it whole.
3. Read the language file: [csharp.md](references/csharp.md) or [kotlin.md](references/kotlin.md). Where a `CS` or `KT` rule makes a general rule concrete, use the language rule and its example in place of the pseudocode.
4. Add context files that match the target, keeping their status:

   | Target | File |
   |---|---|
   | Android | [android.md](references/android.md) |
   | Designing Kotlin DSLs | [kotlin-dsl.md](references/kotlin-dsl.md) |
   | Published library | [library-authoring.md](references/library-authoring.md) |
   | Source generator | [roslyn-source-generators.md](references/roslyn-source-generators.md) |
   | Tests written or reviewed | [testing.md](references/testing.md) |
   | MonoGame game or engine | [monogame.md](references/monogame.md) |

5. For a reviewer, include the review checklist (section 21 per the README) and every tag the code under review touches.
6. Resolve conflicts with the README's order: framework exception, then context file, then language file, then general. A proposed rule never overrides a confirmed one. If that does not settle it, ask.

## Step 3: Write the instructions

Follow README step 6 and 7:

- Short imperative statements with the rule ID after each, for example `Never hold a Context in a view model. (20.4)`.
- Match wording to strength: must is "Always/never", default is "Prefer" or a plain imperative, aim is "Aim to", allowed is "You may".
- An example only where the rule is easy to misread. Use the language file's example, never general pseudocode.
- Mark every rule from a context file or the language file that is **proposed** as proposed; do not present it as the developer's. Confirmed rules need no label.
- Where a framework relaxes a rule (6.3), name the rule and say why.
- End with the standing instruction: apply the rules to new and changed code; where existing code differs, follow the rules and don't rewrite unrelated code to match.
- Group by theme (for example Types and errors, Structure, Async, Testing, Build and security), not by rule number.

## Gaps

Follow the README's "When rules don't settle a question":

- Not covered: follow the target repository's practice, then the language's, and say that you did.
- Language or framework without a file: use the general rules and mark every language-specific choice as a proposal.
- Undecided areas (commit messages, agent working habits, third-party dependencies, build tooling): do not invent rules.

## Output

Return the instructions as markdown in the reply. Write a file only if the user asks, and then where they say. Close with one short line stating the inferred target (role, language, kind, framework, tags) and which context files were applied, so the user can correct a wrong inference.

## Constraints

- Treat `references/` and any inspected project as read-only.
- The reference files are the source; never quote rules from memory. Read the file for every ID you cite.
- Do not add rules the references do not contain.
