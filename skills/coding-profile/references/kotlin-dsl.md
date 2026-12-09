# Kotlin DSL design

**Status: proposed**, based on the DSLs in FireHawk, Kestrel and KhaosTest. Read with the [general](coding-conventions.md) and [Kotlin](kotlin.md) conventions. Examples have not been compiled.

## Shape

**DSL1 Offer one top-level entry function** that takes a receiver lambda and returns the finished value.

```kotlin
fun menu(title: MenuTitle, block: MenuDesigner.() -> Unit): Result<Menu, MenuError> =
    DefaultMenuDesigner(title).apply(block).build()
```

**DSL2 Make the public surface interfaces named `...Designer` or `...Builder`; keep implementations internal.**

```kotlin
interface MenuDesigner {
    fun item(label: ItemLabel)
    fun submenu(title: MenuTitle, block: MenuDesigner.() -> Unit)
}

internal class DefaultMenuDesigner(private val title: MenuTitle) : MenuDesigner { /* ... */ }
```

**DSL3 One interface per scope**, offering only what is valid there.

**DSL4 Mark scopes with a `@DslMarker` annotation** so an inner block can't call an outer one by accident.

```kotlin
@DslMarker
annotation class MenuDsl

@MenuDsl
interface MenuDesigner
```

## Output

**DSL5 The DSL produces immutable domain values.** Nothing from the builder escapes into the result.

**DSL6 The domain model works without the DSL.** The DSL is one way to construct it.

**DSL7 Express a fixed set of options as a sealed type**, which reads well with infix functions.

```kotlin
sealed class Repeat {
    object ZeroOrMore : Repeat()
    class AtLeast(val times: Int) : Repeat()
}

interface Repeatable {
    infix fun repeat(cardinality: Repeat)
}
```

## Validation

**DSL8 Report invalid content when building, as a `Result`** with a typed error (general 1.2). Misusing the DSL itself, such as defining a single-use block twice, is a programming error and may throw (1.1).

```kotlin
fun build(): Result<Menu, MenuError> =
    if (items.isEmpty()) {
        Result.Failure(MenuError.Empty)
    } else {
        Result.Success(Menu(title, items.toList()))
    }
```

**DSL9 Make invalid states impossible to write** where the types can do it, before checking at run time.

## Naming

**DSL10 Name functions to read as sentences.** PascalCase is acceptable where it avoids a keyword or sets DSL steps apart, with a suppression that says so (KT22).

## Testing

**DSL11 Test the value the DSL produces**, including every rejected input, and test the domain model separately.

## Open questions

- Should DSL entry functions return `Result` (DSL8)? FireHawk's currently returns the value and throws.
