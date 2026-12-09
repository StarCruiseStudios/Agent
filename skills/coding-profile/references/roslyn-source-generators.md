# Roslyn source generators

**Status: proposed**, based on the newer pipeline in PhxInject plus standard incremental generator practice. Read with the [general](coding-conventions.md) and [C#](csharp.md) conventions. Examples have not been compiled.

## Pipeline

**RSG1 Implement `IIncrementalGenerator`.**

**RSG2 Structure it as stages: symbols → metadata → generation model → source** *(pipelines confirmed, 11.11)*. A type passes through stages while its meaning holds (11.12).

**RSG3 Find attributed declarations with `ForAttributeWithMetadataName`.**

```csharp
var specifications = context.SyntaxProvider.ForAttributeWithMetadataName(
    SpecificationAttributeName.Value,
    predicate: static (node, _) => node is ClassDeclarationSyntax,
    transform: static (source, token) => SpecificationTransformer.Transform(source, token));
```

Generator hosts create the generator and call static lambdas, so composing in `Initialize` is the framework exception to constructor injection (6.3).

**RSG4 Pass the `CancellationToken` through** and let cancellation propagate.

## Models

**RSG5 Pipeline models are immutable records with value equality**, so unchanged input is not regenerated.

**RSG6 Never keep `ISymbol`, `SyntaxNode`, `Compilation` or `Location` in a model.** Copy out what you need.

**RSG7 Use an equatable collection type** for lists in models.

```csharp
internal sealed record SpecificationMetadata(
    TypeMetadata Type,
    EquatableList<FactoryMetadata> Factories,
    LocationInfo? Location
);
```

**RSG8 If a member is left out of equality, make sure both `Equals` and `GetHashCode` ignore it**, and test that.

## Failures

**RSG9 Invalid user code is an expected failure:** return a result carrying diagnostics, and report them. Don't throw.

**RSG10 Give each diagnostic a stable id, a location and a message that says how to fix it.**

**RSG11 Report all independent errors in one pass**, not only the first.

**RSG12 Catch unexpected exceptions at the stage boundary** and turn them into an internal-error diagnostic, letting `OperationCanceledException` through.

## Emitting

**RSG13 Separate deciding from writing:** the generation model says what to emit, and a renderer writes it.

**RSG14 Make output deterministic:** stable ordering and stable file names.

**RSG15 Emit code that compiles cleanly:** fully qualified type names, nullable annotations and an auto-generated header.

## Testing

**RSG16 Compile the generated output in tests** and assert there are no errors.

**RSG17 Assert on behavior and diagnostics** for each valid and invalid input shape.

**RSG18 Test that an unrelated edit reuses cached steps.**

## Open questions

- Compare generated source against saved snapshots, or only compile and run it?
