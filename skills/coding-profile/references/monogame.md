# MonoGame

**Status: proposed.** Ningine is an older XNA-era design ported to MonoGame, so several rules deliberately differ from it. Read with the [general](coding-conventions.md) and [C#](csharp.md) conventions. Examples have not been compiled.

## Composition and dependencies

**MG1 The `Game` subclass is the composition root.** It creates services and passes them through constructors.

**MG2 Don't use a static `Services` class, and use `Game.Services` only where MonoGame requires it** *(confirmed rule, 6.2 and 6.3)*.

**MG3 Keep engine and game as separate modules**, with the engine never referring to the game.

## Loop

**MG4 `Update` changes state; `Draw` only reads it.**

**MG5 Drive movement and timers from `GameTime`**, passed in, so tests control time.

**MG6 Queue input and game events and process them in one place in `Update`.**

```csharp
protected override void Update(GameTime gameTime) {
    this.input.CollectInto(this.events);
    this.scene.Process(this.events);
    this.scene.Update(gameTime.ElapsedGameTime);
    base.Update(gameTime);
}
```

**MG7 Don't block or await inside `Update` or `Draw`.** Load in the background and hand the result back through a queue.

## Entities

**MG8 Compose entities from small data and behavior parts rather than deep inheritance.**

**MG9 Declare what a behavior needs in its constructor**, so a missing part can't happen at run time.

```csharp
internal sealed class PhysicsBehavior : IBehavior {
    private readonly ITransform transform;
    private readonly IVelocity velocity;

    public PhysicsBehavior(ITransform transform, IVelocity velocity) {
        this.transform = transform;
        this.velocity = velocity;
    }

    public void Update(TimeSpan elapsed) {
        this.transform.Move(this.velocity.Over(elapsed));
    }
}
```

**MG10 Model game states and entity states as closed types**, not integer codes or loose flags.

## Content and resources

**MG11 `ContentManager` owns what it loads:** unload it, don't dispose single assets. Dispose what you create yourself, such as render targets.

**MG12 Name assets through typed constants**, not string literals at call sites.

## Performance

**MG13 Avoid per-frame allocations in measured hot paths.** Pool what profiling shows is costly (19.1).

Structs such as `Vector2` are mutable: keep mutation local and return new values from your own types.

## Testing

**MG14 Keep game rules free of MonoGame graphics types**, so they test without a window.

## Open questions

- Component model (MG8, MG9) in place of Ningine's attribute-declared data modules?
- Should game code follow the immutability rule strictly, given the per-frame cost?
