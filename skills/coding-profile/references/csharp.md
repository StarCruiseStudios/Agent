# C# conventions

Read with the [general conventions](coding-conventions.md). This file holds only what differs or needs more definition in C#. Section numbers in parentheses refer to the general file. Examples have not been compiled.

## Style

**CS1 Use K&R braces:** the opening brace goes on the same line.

```csharp
if (isReady) {
    this.Start();
} else {
    this.Wait();
}
```

**CS2 Prefix interface names with `I`.**

**CS3 Access instance members with `this.`.**

**CS4 Put `using` directives inside the namespace.**

```csharp
namespace Accounts {
    using System.Collections.Generic;

    public interface IStatement {
        int Count { get; }
    }

    internal sealed class Statement : IStatement {
        private readonly IReadOnlyList<Money> entries;

        public Statement(IReadOnlyList<Money> entries) {
            this.entries = entries;
        }

        public int Count => this.entries.Count;
    }
}
```

## Results and absence (1)

**CS5 Use one shared `Result<T, E>`.** Use the project's existing one if it has one; otherwise this shape works. It is a sketch, not an agreed design.

```csharp
public abstract record Result<T, E> {
    private Result() { }

    public sealed record Success(T Value) : Result<T, E>;
    public sealed record Failure(E Error) : Result<T, E>;
}

public static class Result {
    public static Result<T, E> Success<T, E>(T value) {
        return new Result<T, E>.Success(value);
    }

    public static Result<T, E> Failure<T, E>(E error) {
        return new Result<T, E>.Failure(error);
    }
}
```

**CS6 Use nullable reference and value types (`T?`)** for values that are simply optional.

## Types and construction (2, 3)

**CS7 Use `readonly record struct` for semantic wrappers that have no rules to enforce.**

```csharp
public readonly record struct UserId(long Value);
public readonly record struct TaskId(long Value);
```

**CS8 Use a `sealed class` or `sealed record` for validated types.** `default` creates a struct without running any factory.

```csharp
public sealed record EmailAddress {
    public string Value { get; }

    private EmailAddress(string value) {
        this.Value = value;
    }

    public static Result<EmailAddress, EmailError> Parse(string input) {
        var normalized = input.Trim().ToLowerInvariant();
        return normalized.Contains('@')
            ? Result.Success<EmailAddress, EmailError>(new EmailAddress(normalized))
            : Result.Failure<EmailAddress, EmailError>(new EmailError(input));
    }
}
```

Keep validated properties get-only, so a `with` expression can't bypass the factory.

**CS9 Close a hierarchy with a private constructor and nested sealed types.**

```csharp
public abstract record Payment {
    private Payment() { }

    public sealed record Cash(Money Amount) : Payment;
    public sealed record Card(Money Amount, CardId CardId) : Payment;
}
```

C# does not check that a `switch` covers every case. Where that check matters, use a visitor (4):

```csharp
public interface IPaymentVisitor<T> {
    T Visit(Payment.Cash cash);
    T Visit(Payment.Card card);
}
```

with an `abstract T Accept<T>(IPaymentVisitor<T> visitor);` on `Payment`, overridden by each case.

## Behavior placement (4)

**CS10 Use operators for intrinsic behavior and extension methods for interpretations.**

```csharp
public readonly record struct Money(decimal Amount) {
    public static Money operator +(Money left, Money right) {
        return new Money(left.Amount + right.Amount);
    }
}

public static class ReceiptFormatting {
    public static string ToReceiptLine(this Money money) {
        return $"TOTAL {money.Amount:0.00}";
    }
}
```

## Contracts and visibility (5, 8)

**CS11 Express read-only contracts with `IReadOnlyList<T>` and similar**, and a separate mutable interface.

```csharp
public interface ITaskList {
    IReadOnlyList<TaskItem> All { get; }
}

public interface IMutableTaskList : ITaskList {
    void Add(TaskItem task);
}
```

**CS12 Mark implementation types `internal sealed`.**

**CS13 Match folders to namespaces:** `Accounts/Storage/SqlAccountStore.cs` is in `Accounts.Storage`.

## Async (12)

**CS14 Return `Task` and take a `CancellationToken`.**

```csharp
Task<Result<Account, StoreError>> FindAsync(AccountId id, CancellationToken token);
```

**CS15 Never use `.Result` or `.Wait()`** outside an entry point or test, and no `async void` unless a framework requires it.

```csharp
// Avoid
var account = this.store.FindAsync(id, token).Result;

// Prefer
var account = await this.store.FindAsync(id, token);
```

**CS16 Let `OperationCanceledException` propagate.** Catch specific exceptions only.

```csharp
try {
    var account = await this.client.FetchAsync(id, token);
    return Result.Success<Account, StoreError>(account);
} catch (HttpRequestException) {
    return Result.Failure<Account, StoreError>(StoreError.Unavailable);
}
```

**CS17 Use `IAsyncEnumerable<T>` for streams.**

## Resources (16)

**CS18 Implement `IDisposable` (or `IAsyncDisposable`) when you own a disposable, and scope with `using`.**

```csharp
public sealed class Journal : IDisposable {
    private readonly StreamWriter writer;

    private Journal(StreamWriter writer) {
        this.writer = writer;
    }

    public static Journal Open(JournalPath path) {
        return new Journal(File.AppendText(path.Value));
    }

    public void Dispose() {
        this.writer.Dispose();
    }
}

using var journal = Journal.Open(path);
```

## Documentation (10)

**CS19 Use XML documentation comments.**

```csharp
/// <summary>Finds accounts by their identifier.</summary>
public interface IAccountStore {
    /// <summary>Looks up one account.</summary>
    /// <param name="id">The account to look for.</param>
    /// <returns>The account, or a failure saying why it could not be read.</returns>
    Result<Account, StoreError> Find(AccountId id);
}
```

## Testing (7)

**CS20 Use the `Phx.Test` DSL when available.**

```csharp
public class DurationTests : LoggingTestClass {
    [Test]
    public void FromMinutes_ConvertsToSeconds() {
        var minutes = Given("Two minutes", () => 2.0);
        var duration = When("Creating a duration", () => Duration.FromMinutes(minutes));
        Then("It equals 120 seconds", () =>
            Verify.That((duration.TotalSeconds == 120).IsTrue()));
    }
}
```

**CS21 Use NSubstitute for test doubles.**

```csharp
var store = Given("A store", () => Substitute.For<IAccountStore>());
```

**CS22 Share contract tests through an abstract test class.**

```csharp
public abstract class TaskListContract : LoggingTestClass {
    protected abstract IMutableTaskList Create();

    [Test]
    public void Add_StoresTheTask() {
        var list = Given("An empty list", () => this.Create());
        When("A task is added", () => list.Add(new TaskItem()));
        Then("It holds one task", () => Verify.That((list.All.Count == 1).IsTrue()));
    }
}

public class MemoryTaskListTests : TaskListContract {
    protected override IMutableTaskList Create() {
        return new MemoryTaskList();
    }
}
```

## Build (14)

**CS23 Enable nullable reference types, run .NET analyzers and keep shared settings in `Directory.Build.props`.** Analyzer findings fail the build; compiler warnings don't have to.

```xml
<Project>
  <PropertyGroup>
    <Nullable>enable</Nullable>
    <EnableNETAnalyzers>true</EnableNETAnalyzers>
    <CodeAnalysisTreatWarningsAsErrors>true</CodeAnalysisTreatWarningsAsErrors>
  </PropertyGroup>
</Project>
```
