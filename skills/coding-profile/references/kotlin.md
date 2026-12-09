# Kotlin conventions

Read with the [general conventions](coding-conventions.md). This file holds only what differs or needs more definition in Kotlin. Section numbers in parentheses refer to the general file. Examples have not been compiled.

## Naming (9)

**KT1 Don't prefix interfaces with `I`.**

**KT2 The interface takes the plain name; the implementation carries the qualifier.**

```kotlin
// Avoid
interface IObjectPool
class ObjectPool : IObjectPool

// Prefer
interface ObjectPool
class ConcurrentObjectPool : ObjectPool
```

## Results and absence (1)

**KT3 Define a shared `Result<T, E>`.** The built-in `Result` has no error type parameter. Use the project's existing one if it has one.

```kotlin
sealed interface Result<out T, out E> {
    data class Success<T>(val value: T) : Result<T, Nothing>
    data class Failure<E>(val error: E) : Result<Nothing, E>
}
```

**KT4 Use `T?` for simply optional values; don't use `java.util.Optional`.**

## Types and construction (2, 3)

**KT5 Use value classes for semantic wrappers.**

```kotlin
@JvmInline value class UserId(val value: Long)
@JvmInline value class TaskId(val value: Long)
```

**KT6 Validate through a companion factory behind a private constructor.** Don't validate with `require` in `init`, since the constructor must not throw.

```kotlin
@JvmInline
value class EmailAddress private constructor(val value: String) {
    companion object {
        fun parse(input: String): Result<EmailAddress, EmailError> {
            val normalized = input.trim().lowercase()
            return if ('@' in normalized) {
                Result.Success(EmailAddress(normalized))
            } else {
                Result.Failure(EmailError(input))
            }
        }
    }
}
```

For validated types, prefer a value class or a plain class: a `data class` can expose its private constructor through `copy()`, depending on the Kotlin version and settings.

**KT7 Have one constructor: use the primary constructor, with factories for other paths.**

```kotlin
class Distance private constructor(private val meters: Double) {
    companion object {
        fun meters(value: Double) = Distance(value)
        fun kilometers(value: Double) = Distance(value * 1000)
    }
}
```

**KT8 Use `sealed` types for closed hierarchies and `data class` for plain immutable values.** An exhaustive `when` checks every case.

```kotlin
sealed interface Qualifier {
    object None : Qualifier
    data class Label(val text: LabelText) : Qualifier
}

data class Cursor(val index: Int, val line: Int) {
    fun nextLine() = copy(line = line + 1)
}
```

## Behavior placement (4)

**KT9 Use extension functions for interpretations**, or visitors where there are many cases and operations.

```kotlin
sealed class Expression {
    class Number(val value: Int) : Expression()
    class Sum(val left: Expression, val right: Expression) : Expression()
}

fun Expression.evaluate(): Int = when (this) {
    is Expression.Number -> value
    is Expression.Sum -> left.evaluate() + right.evaluate()
}
```

## Visibility (8)

**KT10 Mark implementation types `internal`.** The default is public, so this has to be written.

```kotlin
interface Matcher {
    fun matches(input: String): Boolean
}

internal class LiteralMatcher(private val literal: String) : Matcher {
    override fun matches(input: String) = input == literal
}
```

## Dependencies (6)

**KT11 On Android, field injection is the allowed exception** for classes the framework creates.

```kotlin
@AndroidEntryPoint
class TimerFragment : Fragment() {
    @Inject lateinit var reminders: Reminders
}
```

## Async (12)

**KT12 Use `suspend` for I/O and `Flow` for streams.**

```kotlin
interface TaskStore {
    fun observeAll(): Flow<List<Task>>
    suspend fun find(id: TaskId): Result<Task, StoreError>
}
```

**KT13 Let `CancellationException` propagate.** Don't catch `Exception` or use `runCatching` around suspending calls.

```kotlin
try {
    Result.Success(client.fetch(id))
} catch (e: IOException) {
    Result.Failure(StoreError.Unavailable)
}
```

**KT14 Give coroutines an owning scope.** No `GlobalScope`; no `runBlocking` outside an entry point or test.

```kotlin
class Sync(private val scope: CoroutineScope, private val store: SyncStore) {
    fun start(): Job = scope.launch { store.sync() }
}
```

**KT15 Inject dispatchers and clocks, and guard shared state with a `Mutex`.**

```kotlin
class Timer(private val clock: Clock, private val dispatcher: CoroutineDispatcher) {
    suspend fun start(): Instant = withContext(dispatcher) { clock.now() }
}

class Counter {
    private val mutex = Mutex()
    private var count = 0

    suspend fun next(): Int = mutex.withLock { ++count }
}
```

## Resources (16)

**KT16 Scope `Closeable` resources with `use`.**

```kotlin
file.bufferedReader().use { reader -> parse(reader) }
```

## Documentation (10)

**KT17 Use KDoc.**

```kotlin
/** Finds accounts by their identifier. */
interface AccountStore {
    /**
     * @param id the account to look for.
     * @return the account, or [StoreError.NotFound] as the failure.
     */
    fun find(id: AccountId): Result<Account, StoreError>
}
```

## Testing (7)

**KT18 Name tests as sentences.**

```kotlin
@Test
fun `adding two numbers returns their sum`() {
    // Given
    val sum = Expression.Sum(Expression.Number(2), Expression.Number(3))

    // When
    val result = sum.evaluate()

    // Then
    assertEquals(5, result)
}
```

**KT19 Use the KhaosTest DSL when available**, with `withEach` for table-driven cases.

```kotlin
object EmailSpecification : KhaosSpecification {
    val `Bad addresses are rejected` = Feature {
        withEach("", "   ", "sam.example.com") {
            Scenario("Rejecting '$this'") {
                val input = Given("A bad address") { this@withEach }
                val result = When("It is parsed") { EmailAddress.parse(input) }
                Then("The failure names the input") {
                    Verify.that((result as Result.Failure).error.input isEqualTo input)
                }
            }
        }
    }
}
```

**KT20 Use MockK for test doubles.**

```kotlin
val mailer = Given("A mailer") { mockk<Mailer>(relaxed = true) }
val reminders = Given("Reminders using it") { MailReminders(mailer) }
When("A reminder is sent") { reminders.send(TaskId(1)) }
Then("The mailer is asked to send it") { verify { mailer.send(TaskId(1)) } }
```

## Build (14)

**KT21 Run detekt and let its findings fail the build.** Keep shared settings in `buildSrc` or a convention plugin.

```kotlin
detekt {
    ignoreFailures = false
}
```

**KT22 Suppress narrowly and say why.**

```kotlin
@Suppress("FunctionName")   // PascalCase avoids a clash with the `when` keyword
fun When(description: String, action: () -> Unit)
```

## Persistence (15)

**KT23 With Room, add a `Migration` for each schema change.**

```kotlin
val Migration2To3 = object : Migration(2, 3) {
    override fun migrate(db: SupportSQLiteDatabase) {
        db.execSQL("ALTER TABLE tags ADD COLUMN archived INTEGER NOT NULL DEFAULT 0")
    }
}
```

## View models (20)

**KT24 Expose a `StateFlow`, queue events in a `Channel` with one consumer, and hold no `Context`.**

```kotlin
sealed interface FoldersEvent {
    data class CreateRequested(val name: FolderName) : FoldersEvent
}

data class FoldersState(val folders: List<Folder> = emptyList(), val error: FolderError? = null)

class FoldersViewModel(private val createFolder: CreateFolderOperation) : ViewModel() {
    private val events = Channel<FoldersEvent>(Channel.UNLIMITED)
    private val mutableState = MutableStateFlow(FoldersState())
    val state: StateFlow<FoldersState> = mutableState.asStateFlow()

    init {
        viewModelScope.launch { for (event in events) process(event) }
    }

    fun send(event: FoldersEvent) {
        events.trySend(event)
    }

    private suspend fun process(event: FoldersEvent) = when (event) {
        is FoldersEvent.CreateRequested -> create(event.name)
    }

    private suspend fun create(name: FolderName) {
        mutableState.value = when (val result = createFolder.create(name)) {
            is Result.Success -> state.value.copy(folders = state.value.folders + result.value, error = null)
            is Result.Failure -> state.value.copy(error = result.error)
        }
    }
}
```
