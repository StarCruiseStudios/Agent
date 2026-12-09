# Testing

**Status:** TS1–TS8 restate confirmed rules. TS9 onward are proposed. Read with general section 7 and the language file. Examples have not been compiled.

## Confirmed

**TS1 Structure every test as Given/When/Then** (7.1).

**TS2 Use the KhaosTest or `Phx.Test` DSL when available; otherwise comments** (7.2, 7.3).

**TS3 Test all behavior and every edge case.** Coverage numbers are not the goal (7.4).

**TS4 A change in behavior should fail a test** (7.5).

**TS5 Use table-driven cases for one behavior over many inputs** (7.6).

**TS6 Share contract tests across implementations** (7.7).

**TS7 Use a mocking library:** MockK or NSubstitute (7.8).

**TS8 Name Kotlin tests as sentences** (KT18).

## Finding edge cases (proposed)

**TS9 Walk this list for each behavior:** empty, blank and absent; zero, one and many; each boundary and one past it; duplicates; every case of a closed hierarchy; every failure the signature can return; cancellation; and concurrent use where promised.

## DSL use

KhaosTest:

```kotlin
object FolderSpecification : KhaosSpecification {
    val `Creating a folder` = Feature {
        Scenario("The name is already taken") {
            val repository = Given("A repository holding 'Work'") { repositoryWith("Work") }
            val operation = Given("The operation") { DefaultCreateFolder(repository) }
            val result = When("'Work' is created again") { operation.create(FolderName("Work")) }
            Then("It fails as a duplicate", FolderError.DuplicateName) { expected ->
                Verify.that((result as Result.Failure).error isEqualTo expected)
            }
        }
    }
}
```

`Phx.Test`:

```csharp
public class EmailAddressTests : LoggingTestClass {
    [TestCase("")]
    [TestCase("   ")]
    [TestCase("sam.example.com")]
    public void Parse_RejectsBadInput(string bad) {
        var input = Given("A bad address", () => bad);
        var result = When("It is parsed", () => EmailAddress.Parse(input));
        Then("It fails", () =>
            Verify.That((result is Result<EmailAddress, EmailError>.Failure).IsTrue()));
    }
}
```

## Levels (proposed)

**TS10 Unit test** behavior with collaborators mocked at your own interfaces.

**TS11 Integration test** each adapter against the real thing or a local stand-in: database, file system, network, compiler. Don't mock types you don't own.

**TS12 Keep a few end-to-end tests** through the public entry point.

## Hygiene (proposed)

**TS13 Tests are independent** and can run in any order or in parallel.

**TS14 No real time, randomness or network in unit tests:** inject clocks, dispatchers and random sources.

**TS15 Every bug fix starts with a test that fails without it.**

**TS16 Don't disable or weaken a test to make a change pass.** Say why it is wrong, or fix the code.
