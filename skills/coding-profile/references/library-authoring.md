# Library authoring

**Status: proposed**, apart from rules marked *(confirmed)*. Versioning and deprecation have not been discussed. Read with the [general conventions](coding-conventions.md) and the language file. Examples have not been compiled.

## Public surface

**LIB1 Expose interfaces, the types in their signatures and an entry point; keep the rest internal** *(confirmed, 11.4)*.

**LIB2 Keep third-party types out of the public API** *(confirmed, 11.5)*, so a dependency can change without breaking callers.

**LIB3 Make the public surface a deliberate choice.** In Kotlin, turn on explicit API mode; in C#, write the accessibility on every member.

```kotlin
kotlin {
    explicitApi()
}
```

**LIB4 Document every public contract**, including the failures returned *(confirmed, 10.1)*.

## Behavior toward callers

**LIB5 Return expected failures as `Result<T, E>`** with an error type the library owns *(confirmed, 1.2–1.3)*.

**LIB6 Don't impose infrastructure.** Take loggers, clocks and dispatchers as injected interfaces, and provide a default only through the entry point.

**LIB7 Keep no global mutable state.** Two instances must not affect each other.

**LIB8 A static entry point only composes** *(confirmed, 6.4)*.

## Compatibility

**LIB9 Use semantic versioning:** breaking changes raise the major version, additions the minor, fixes the patch. Before 1.0, a minor version may break.

**LIB10 Deprecate before removing**, naming the replacement, and remove no earlier than the next major version.

```csharp
[Obsolete("Use FindAsync. Will be removed in 3.0.")]
public Account Find(AccountId id) { /* ... */ }
```

```kotlin
@Deprecated("Use find(id)", ReplaceWith("find(id)"))
fun lookup(id: AccountId) = find(id)
```

**LIB11 Treat these as breaking:** removing or renaming public members, adding a member to an interface callers implement, adding a case to a closed hierarchy callers match on, and changing which failures are returned.

**LIB12 Record changes for callers in a changelog**, with migration steps for breaking ones.

## Shape of the project

**LIB13 One module per concern, usable on its own** *(confirmed, 11.1)*. Group packages by concept *(confirmed, 11.6)*.

**LIB14 Keep dependencies few.** A foundation library depends on nothing it doesn't need.

**LIB15 Ship an example that uses the library through its public API only.**

## Testing

**LIB16 Test through the public contract**, and share contract tests across implementations *(confirmed, 7.7)*. Offer them to callers when callers implement your interfaces.

## Open questions

- Semantic versioning and the deprecation window (LIB9, LIB10)?
- Should libraries check binary compatibility automatically?
