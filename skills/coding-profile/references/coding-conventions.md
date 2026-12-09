# Coding conventions

The general rules, for any language. Language files add only what differs or needs more definition: [C#](csharp.md), [Kotlin](kotlin.md). To build instructions for a role, language or framework, start with the [guide](README.md).

Apply these rules to new and changed code. Where existing code does otherwise, follow the rules, and don't rewrite unrelated code to match.

## How to read the examples

Examples are illustrative pseudocode, not a real language.

```text
type Name wraps T              a distinct type around one value
union Name = A | B(field: T)   a closed set of alternatives
value Name(field: T)           an immutable value type
class Name implements I        a class
private constructor(...)       only the type itself can call it
static name(...) -> T          a factory or other type-level function
T?                             may be absent
Result<T, E>                   success with a T, or failure with an E
```

## Contents

1. [Errors and absence](#1-errors-and-absence)
2. [Types](#2-types)
3. [Construction](#3-construction)
4. [Behavior placement](#4-behavior-placement)
5. [Interfaces](#5-interfaces)
6. [Dependencies](#6-dependencies)
7. [Testing](#7-testing)
8. [Code structure](#8-code-structure)
9. [Naming](#9-naming)
10. [Documentation](#10-documentation)
11. [Architecture](#11-architecture)
12. [Async and concurrency](#12-async-and-concurrency)
13. [Logging](#13-logging)
14. [Build](#14-build)
15. [Serialization and persistence](#15-serialization-and-persistence)
16. [Resources](#16-resources)
17. [Security](#17-security)
18. [Comments and TODOs](#18-comments-and-todos)
19. [Performance](#19-performance)
20. [View models](#20-view-models)
21. [Review checklist](#21-review-checklist)

## 1. Errors and absence

**1.1 Exceptions are exceptional.** A broken invariant or programming error may throw.

**1.2 Capture known, handleable error cases in a result.** A failure the caller can expect and act on is part of the return type.

```text
// Avoid: an expected outcome reported by throwing
withdraw(amount: Money) -> Money
    if amount > balance: throw InsufficientFunds

// Prefer
withdraw(amount: Money) -> Result<Money, WithdrawError>
    if amount > balance: return Failure(WithdrawError.InsufficientFunds)
```

**1.3 Use one shared `Result<T, E>`** with a typed error, rather than a result type per operation.

```text
union Result<T, E> = Success(value: T) | Failure(error: E)

union WithdrawError = InsufficientFunds | AccountClosed
```

**1.4 Express absence by what it means.**

| Absence means | Use |
|---|---|
| The value is simply optional | A nullable type |
| A failure the caller should handle | `Result<T, E>` |
| A variant that behaves like the others | A "nothing" case |

Don't use an `Optional` wrapper type.

```text
value TimeEntry(start: Instant, end: Instant?)       // no end: still running
find(id: AccountId) -> Result<Account, StoreError>   // missing is a failure
union Qualifier = None | Label(text: LabelText)      // "none" is a variant
```

## 2. Types

**2.1 Type by meaning, not just by shape.** Different things get different types, even when their rules and behavior are identical.

```text
// Avoid: the arguments can be swapped unnoticed
assign(userId: Integer, taskId: Integer)

// Prefer
type UserId wraps Integer
type TaskId wraps Integer
assign(userId: UserId, taskId: TaskId)
```

**2.2 A type needs a rule or behavior to carry.** Distinct meaning counts: it stops one value being used as another. A name alone, with nothing to keep apart or enforce, is not a reason.

**2.3 Make a type to hide a unit or representation.**

```text
value Distance
    private constructor(meters: Decimal)
    static meters(n) -> Distance
    static kilometers(n) -> Distance
```

**2.4 Make "nothing" its own case** when it behaves like any other variant.

```text
union Discount = NoDiscount | Percentage(rate: Rate) | Fixed(amount: Money)
```

**2.5 Name the kinds of failure a caller can act on.**

```text
union StoreError = NotFound | AccessDenied | Unavailable
```

**2.6 Group values that travel together.**

```text
value Cursor(index: Integer, line: Integer, startOfLine: Integer)
    column -> index - startOfLine
```

**2.7 Use a builder for construction that takes several steps.** The finished object is complete.

```text
class MenuBuilder
    add(item: MenuItem) -> MenuBuilder
    build() -> Menu
```

**2.8 Give value types equality and a readable string.**

```text
value Version(major: Integer, minor: Integer)
    equals      by major and minor
    toString -> "{major}.{minor}"
```

## 3. Construction

**3.1 A class has a single constructor.**

**3.2 The constructor never throws.**

**3.3 Use value types to provide guarantees when practical.**

**3.4 Make the constructor private and expose factory methods** when you need validation, transformation or multiple construction paths.

```text
value EmailAddress
    private constructor(text: String)

    static parse(input: String) -> Result<EmailAddress, EmailError>
        normalized = lowercase(trim(input))
        if "@" not in normalized: return Failure(EmailError(input))
        return Success(EmailAddress(normalized))
```

```text
value Duration
    private constructor(totalSeconds: Decimal)
    static fromSeconds(n) -> Duration
    static fromMinutes(n) -> Duration      // converts, then constructs
```

## 4. Behavior placement

**4.1 In general, behavior intrinsic to a type stays on the type.**

**4.2 In general, interpretations of a type live outside it**, for example in visitors or extension functions.

```text
union Expression = Number(value) | Sum(left: Expression, right: Expression)

// One interpretation per function, each handling every case
evaluate(e: Expression) -> Integer
render(e: Expression) -> String
```

```text
value Money(amount: Decimal)
    plus(other: Money) -> Money        // intrinsic

toReceiptLine(money: Money) -> String  // interpretation, lives elsewhere
```

## 5. Interfaces

**5.1 Put an interface in front of services and contracts by default**, even with only one implementation. Values such as `Money` or `UserId` don't need one.

```text
interface AccountStore
    find(id: AccountId) -> Result<Account, StoreError>

internal class SqlAccountStore implements AccountStore
```

**5.2 Keep interfaces narrow:** one per capability a caller needs.

```text
interface Startable    start()
interface Pausable     pause()
```

**5.3 Vary by configuration with named instances of one class, not subclasses.**

```text
class LengthRule
    private constructor(min, max)
    allows(text: String) -> Boolean

    static Username = LengthRule(3, 20)
    static Title    = LengthRule(1, 80)
```

## 6. Dependencies

**6.1 Dependencies come in through the constructor only.**

**6.2 No static instances or service locators.**

```text
// Avoid
class Reminders
    send(id) -> Services.mailer.send(id)

// Prefer
class MailReminders implements Reminders
    constructor(mailer: Mailer)
    send(id) -> mailer.send(id)
```

**6.3 Exception:** when a framework doesn't support clean dependency inversion, use what it does support.

```text
// The framework creates this screen itself, so it injects a field
class TimerScreen extends FrameworkScreen
    injected field reminders: Reminders
```

**6.4 A library may have a static entry point**, as long as everything behind it is wired through constructors.

```text
module Accounts
    static open(config: AccountsConfig) -> AccountService
        return DefaultAccountService(SqlAccountStore(config))
```

## 7. Testing

**7.1 Structure tests as Given/When/Then.**

**7.2 Use the KhaosTest or `Phx.Test` DSL when available.**

```text
test "an email address is normalized"
    input  = Given "an untidy address"    -> "  Sam@Example.COM "
    result = When  "it is parsed"         -> EmailAddress.parse(input)
    Then   "it is accepted in lower case" -> result is Success("sam@example.com")
```

**7.3 Otherwise, mark the sections with comments.**

```text
test "adding two numbers returns their sum"
    // Given
    sum = Sum(Number(2), Number(3))
    // When
    result = evaluate(sum)
    // Then
    assert result == 5
```

**7.4 Test all behavior.** Every edge case must be handled and validated. Line or branch coverage is not the goal.

**7.5 Write tests that would catch a change in behavior.** The aim is what mutation testing checks, without running it (it takes too long): if altering the code would leave every test passing, a test is missing or too weak.

**7.6 Use table-driven cases** for the same behavior over many inputs.

```text
for each input in ["", "   ", "sam.example.com"]      // empty, blank, no "@"
    test "rejects '{input}'"
        result = When "it is parsed" -> EmailAddress.parse(input)
        Then "the failure names the input" -> result is Failure(EmailError(input))
```

**7.7 Share contract tests across implementations of an interface.**

```text
abstract tests TaskListContract
    abstract create() -> MutableTaskList

    test "adding stores the task"
        list = Given "an empty list"  -> create()
        When "a task is added"        -> list.add(task)
        Then "it holds one task"      -> list.all.count == 1

tests MemoryTaskList extends TaskListContract
    create() -> MemoryTaskList()
```

**7.8 Use a mocking library for test doubles** rather than hand-written fakes.

```text
mailer = Given "a mailer"               -> mock(Mailer)
When "a reminder is sent"               -> MailReminders(mailer).send(taskId)
Then "the mailer is asked to send it"   -> verify mailer.send(taskId)
```

## 8. Code structure

**8.1 Keep functions short.** A typical body is a few lines; name the steps of anything longer.

```text
register(input: String) -> Result<Account, EmailError>
    parsed = EmailAddress.parse(input)
    return parsed.map(createAccount)
```

**8.2 Keep one main type per file, named after it.** Small declarations that only serve that type can share its file.

```text
accounts/
  EmailAddress     // EmailAddress and its EmailError
  Mailer
  MailReminders
```

**8.3 Keep read-only and mutable contracts apart.** Hand out the read-only one unless the caller has to change things.

```text
interface TaskList                          all() -> List<Task>
interface MutableTaskList extends TaskList  add(task: Task)
```

**8.4 Hide implementation types inside their module.** Publish the contract and keep the class internal.

```text
public   interface Matcher
internal class LiteralMatcher implements Matcher
```

**8.5 Prefer immutable data.** Return a new value instead of changing one.

```text
value Cursor(index, line)
    nextLine() -> Cursor(index, line + 1)
```

**8.6 Model a fixed set of alternatives as a closed hierarchy.**

```text
union Payment = Cash(amount: Money) | Card(amount: Money, card: CardId)
```

**8.7 Match folders to namespaces or packages.**

```text
accounts/storage/SqlAccountStore   ->  accounts.storage
```

## 9. Naming

| Rule | Name | Meaning |
|---|---|---|
| **9.1** | `Repository` | Stores and retrieves domain objects |
| **9.2** | `Operation` | One thing the app can do |
| **9.3** | `Factory` | Creates objects |
| **9.4** | `Builder` | Assembles one object over several steps |
| **9.5** | `Visitor` | Interprets a closed hierarchy |
| **9.6** | `Transformer`, `Mapper` | Converts one model to another |
| **9.7** | `Service` | A stateful or long-lived capability, not a catch-all |

**9.8 Avoid vague names** such as `Manager`, `Helper` and `Util`.

```text
// Avoid          // Prefer
WindowManager     WindowRegistry
PlayerIdUtils     toIndex(id: PlayerId)
```

## 10. Documentation

**10.1 Document public library contracts.** Say what the caller can rely on, including the failures returned.

```text
/// Finds accounts by their identifier.
interface AccountStore
    /// Returns the account, or NotFound if there is none.
    find(id: AccountId) -> Result<Account, StoreError>
```

## 11. Architecture

### Modules

**11.1 A module is something that could be used or replaced on its own.**

```text
foundation      utility library, useful without the rest
engine          implementation
app             application using it
```

**11.2 Dependencies point one way, with no cycles between packages.**

```text
// Avoid                              // Prefer
db.timer         -> repository.timer  db.timer         -> repository.timer
repository.timer -> db.timer          repository.timer -> (nothing in db)
```

**11.3 Split contracts into their own module only when multiple implementations are needed**, such as a network or IPC client alongside the server's library. Otherwise keep interfaces and implementation together.

```text
accounts-api       AccountStore, Account, AccountId
accounts-server    library implementation          -> accounts-api
accounts-client    calls the server over network   -> accounts-api

accounts           one implementation: no split
```

### Public API

**11.4 The public API is interfaces, the types in their signatures and an entry point.** Everything else is internal.

```text
public   interface AccountService
public   value Account, AccountId
public   static Accounts.open(config) -> AccountService
internal class DefaultAccountService, SqlAccountStore
```

**11.5 Keep third-party and platform types out of contracts.**

```text
// Avoid:  resize(size: ThirdPartyVector2)
// Prefer: resize(size: WindowSize)
```

### Packages

**11.6 In libraries, group packages by concept**, not by kind of class.

```text
// Avoid          // Prefer
interfaces/       grammar/
impl/             parse/
exceptions/       serialization/
```

**11.7 In applications, group packages by layer first, then by feature.**

```text
app/
  db/{tags,timer}
  operations/{tags,timer}
  repository/{tags,timer}
  ui/{tasks,timer}
```

### Layers

**11.8 Each layer holds one kind of thing and depends only inward.**

| Layer | Holds | May depend on |
|---|---|---|
| Domain and contracts | Value types, closed hierarchies, results, service interfaces | Foundation only |
| Operations (applications) | One interface per thing the app can do | Domain, repository interfaces |
| Behavior | Services, visitors, pipeline stages | Domain |
| Adapters | Database, window system, test platform, compiler | Domain |
| Composition | Creates implementations and passes them in | Everything |

**11.9 Applications have an operations layer between the UI and the repositories.** Call them "operations", not "use cases".

```text
interface CreateFolderOperation
    create(name: FolderName) -> Result<Folder, FolderError>

class FoldersViewModel
    constructor(createFolder: CreateFolderOperation)
```

**11.10 Adapters convert their own types to domain types at the edge.**

```text
internal value TagRow(id: Integer, name: String)
    toTag() -> Tag(TagId(id), TagName(name))
```

### Pipelines

**11.11 Structure multi-step processing as a pipeline of stages.**

**11.12 Model each stage by meaning.** Use a new type when the data means something different at that stage, and pass a type through when its meaning holds.

```text
value ParsedClass(name: QualifiedName, members: List<ParsedMember>)
value InjectionPlan(name: QualifiedName, steps: List<InjectionStep>)
// Different meanings, different types. QualifiedName holds across both.

analyze(parsed: ParsedClass) -> InjectionPlan
```

## 12. Async and concurrency

**12.1 I/O is async.** Pure computation stays synchronous.

```text
async find(id: AccountId) -> Result<Account, StoreError>
```

**12.2 Never block on async work** outside an entry point or test.

```text
// Avoid:  account = find(id).blockUntilDone()
// Prefer: account = await find(id)
```

**12.3 Pass cancellation through.** It is never turned into a `Result`.

```text
try
    return Success(await client.fetch(id, cancellation))
catch NetworkError                    // not "catch everything"
    return Failure(StoreError.Unavailable)
```

**12.4 Give every background task an owner** that can cancel and await it. No fire-and-forget, except where a framework requires it.

```text
class Sync
    constructor(owner: TaskScope, store: SyncStore)
    start() -> owner.launch(store.sync)
```

**12.5 Inject schedulers and clocks.**

```text
class Timer
    constructor(clock: Clock, scheduler: Scheduler)
```

**12.6 Avoid shared mutable state.** Prefer immutable values and message passing; where state must be shared, one type owns and guards it.

```text
class Counter
    private count, lock
    next() -> with lock: increment and return count
```

**12.7 Document and test thread safety** wherever a contract promises it.

```text
/// Safe for concurrent use: no two callers receive the same id.
interface IdSource
```

**12.8 Use streams for data that changes over time**, and a single async result otherwise.

```text
observeAll() -> Stream<List<Task>>
async find(id: TaskId) -> Result<Task, StoreError>
```

## 13. Logging

**13.1 Inject loggers through the constructor, behind an interface.**

**13.2 A type that represents a significant logical boundary constructs its own child of the provided logger.**

```text
class SyncService
    constructor(parent: Logger, store: SyncStore)
        logger = parent.child("sync")
```

**13.3 Log state changes and boundary events** such as I/O and external calls, not every step.

```text
logger.info "sync started"
result = store.sync()
logger.info "sync finished"
```

**13.4 Log a failure once, where it is handled**, not at every layer it passes through.

```text
load(id) -> store.find(id)                 // passes the failure on, no log

match tasks.load(id)                       // handles it, logs it
    Success(task)  -> show(task)
    Failure(error) -> logger.info "task unavailable: {error}"; showMissing()
```

**13.5 Reserve error level for unexpected failures.** An expected `Result` failure is not an error.

**13.6 Never log secrets or personal data.**

```text
// Avoid:  "signing in {email} with {password}"
// Prefer: "signing in user {userId}"
```

## 14. Build

**14.1 Turn nullability checks on.** Compiler warnings don't need to be errors.

**14.2 Run a linter or analyzer in the build, and let its findings fail it.**

**14.3 Keep a suppression as narrow as possible and say why.**

```text
suppress "FunctionName" on this function   // avoids a clash with a keyword
```

**14.4 Keep shared build settings in one place**, not repeated per module.

## 15. Serialization and persistence

**15.1 Keep wire and storage types separate** from domain types and from each other, converting at the edge.

```text
internal value AccountDto(id: Integer, email: String)    // wire
internal value AccountRow(uid: Integer, email: String)   // storage
value Account(id: AccountId, email: EmailAddress)        // domain
```

**15.2 Every schema change has a migration, tested against data in the old shape.**

```text
migration 2 -> 3
    add column tags.archived, default false

test: load version 2 data, migrate, verify existing tags are not archived
```

**15.3 Never edit a released migration.** Add a new one.

## 16. Resources

**16.1 Whoever creates a resource disposes it.** Something passed in belongs to the caller.

**16.2 Use the language's scoped disposal** for scoped lifetimes. A type that holds a disposable it owns is disposable itself.

```text
class Journal implements Disposable
    private constructor(writer: Writer)
    static open(path) -> Journal(openWriter(path))   // created here, so owned
    dispose() -> writer.dispose()

using reader = open(file)
    parse(reader)
```

## 17. Security

**17.1 Validate outside input at the edge** by parsing it into a domain type.

```text
handle(request) -> EmailAddress.parse(request.email).map(register)
```

**17.2 Take secrets from the environment or a secret store**, never from source or committed configuration.

```text
// Avoid:  key = ApiKey("abc123")
// Prefer: key = secrets.get(PaymentsApiKey)
```

## 18. Comments and TODOs

**18.1 Comments explain why, not what.**

**18.2 Use inline comments sparingly.** Prefer descriptive names.

```text
// Avoid:  d = 30                    // days before an invite expires
// Prefer: inviteLifetimeDays = 30
```

**18.3 A TODO says what is missing and why**, and links to an issue if there is one.

```text
// TODO: retry on timeout; waiting until the server makes sync idempotent
```

**18.4 No commented-out code.**

## 19. Performance

**19.1 Write the clear version first,** and measure before and after optimizing.

**19.2 Give a non-obvious optimization a comment with the reason.**

```text
// Indexed once: linear lookup dominated profiling of large grammars
rulesByName = index(rules, by: name)
```

## 20. View models

**20.1 Expose one immutable state object,** updated only by the view model.

**20.2 The UI sends events and renders state;** logic goes through operations.

**20.3 Process all UI events through a queue.**

**20.4 Don't hold UI framework objects** in a view model.

```text
union FoldersEvent = CreateRequested(name: FolderName)
value FoldersState(folders: List<Folder>, error: FolderError?)

class FoldersViewModel
    constructor(createFolder: CreateFolderOperation)
    state: observable FoldersState       // read-only to the UI

    send(event) -> queue.add(event)

    // one consumer, so events are processed one at a time, in order
    for each event in queue
        match createFolder.create(event.name)
            Success(folder) -> state = state with folder added, no error
            Failure(error)  -> state = state with error
```

## 21. Review checklist

Check before finishing a change.

- [ ] No old names, namespaces or references left after a move or removal.
- [ ] No near-identical blocks left in place.
- [ ] No stubs, placeholders or unwired code.
- [ ] Documentation matches what the code does, including failures.
