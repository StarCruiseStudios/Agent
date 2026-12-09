# Android conventions

**Status: proposed.** Rules marked *(confirmed)* restate agreed rules; the rest are not yet reviewed. Read with the [general](coding-conventions.md) and [Kotlin](kotlin.md) conventions. Examples have not been compiled.

## Structure

**AN1 Group by layer, then by feature** *(confirmed)*: `db/`, `operations/`, `repository/`, `ui/`.

**AN2 Keep Android types in `ui` and adapter packages.** Domain, operations and repository interfaces compile without the Android SDK.

## UI

**AN3 Use Jetpack Compose for new screens.** Don't convert existing View screens unless asked.

**AN4 Split a screen into a stateful route and a stateless screen.** The screen takes state and an event callback, so it can be previewed and tested alone.

```kotlin
@Composable
fun FoldersRoute(viewModel: FoldersViewModel) {
    val state by viewModel.state.collectAsStateWithLifecycle()
    FoldersScreen(state, viewModel::send)
}

@Composable
fun FoldersScreen(state: FoldersState, send: (FoldersEvent) -> Unit) { /* render only */ }
```

**AN5 View models expose one state, queue events and hold no `Context`** *(confirmed, see KT24)*.

**AN6 Keep text and colors as resources or theme values.** State carries identifiers and domain values, and the UI turns them into strings.

```kotlin
// Avoid: val errorMessage: String = context.getString(R.string.duplicate)
// Prefer
val error: FolderError?

@StringRes
fun FolderError.messageId(): Int = when (this) {
    FolderError.DuplicateName -> R.string.folder_duplicate
}
```

## Lifecycle and background work

**AN7 Collect flows with lifecycle awareness** (`collectAsStateWithLifecycle`, `repeatOnLifecycle`).

**AN8 Run screen work in `viewModelScope`; run work that must outlive the process in WorkManager.**

## Dependencies

**AN9 Use Hilt. Inject constructors; use field injection only where Android creates the class** *(exception confirmed, see KT11)*.

**AN10 Bind interfaces to implementations in modules**, one module per feature layer.

```kotlin
@Module
@InstallIn(SingletonComponent::class)
internal interface FolderBindings {
    @Binds fun folderRepository(implementation: RoomFolderRepository): FolderRepository
}
```

## Persistence

**AN11 Room entities and DAOs stay internal to `db`** and map to domain types at the edge *(confirmed, general 11.10)*.

**AN12 Return `Flow` for data the UI watches** and `suspend` results for one-off work.

**AN13 Export the schema and test each migration** with `MigrationTestHelper`.

**AN14 Enforce uniqueness with a database index**, and turn the violation into a typed failure.

```kotlin
@Entity(tableName = "tags", indices = [Index(value = ["name"], unique = true)])
internal data class TagEntity(@PrimaryKey(autoGenerate = true) val uid: Long = 0, val name: String)
```

## Testing

**AN15 Test view models and operations as plain JVM tests**, injecting dispatchers. Use instrumented tests for Room, migrations and UI behavior.

## Open questions

- Compose for all new screens (AN3)?
- Which navigation approach?
- Single module, or modules per feature?
