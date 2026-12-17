# opts-debugging

Runtime debugging toolkit for OPTS (ISS-152 story D). Std-only, no other OPTS crate, no Bevy.

## What it does

- **Invariant macros** (`opts_debugging::invariant`):
  - `invariant!(cond, "message {args}")` checks a condition.
  - `invariant_eq!(a, b, "message")` and `invariant_ne!(a, b, "message")` compare two values.
  - In a debug build a failed check panics with the failed condition text, the message and `file:line`.
    For the comparisons the panic also prints both values.
  - In a release build the checks compile to an `if` that is never taken: the condition and the
    operands are not evaluated.

## How to use

```toml
[dependencies]
opts-debugging = { path = "../opts-debugging" }
```

```rust
use opts_debugging::{invariant, invariant_eq};

invariant!(lanes > 0, "a road has at least one lane, got {lanes}");
invariant_eq!(sum, expected, "the lane lengths add up");
```

### The `invariants` feature

The feature is off by default. Enable it to keep the checks in every build, release included:

```sh
cargo build --release --features opts-debugging/invariants
```

The feature is read from this crate's own build. The checks in a crate that uses the macros
are on when that crate is built with `debug_assertions`, or when `opts-debugging` is built with
the feature.

## What it does not do

- It does not catch a failed check in a release build unless the feature is on. A disabled check
  costs nothing, so it does not report anything either.
- It is not a crash reporter, a logger or a timing tool. Those are planned for the rest of story D
  and story L (`opts-logging`).
- It does not read frame, timing or trace files. Those are in `opts-debugger`.
- It does not add a `Debug` or `PartialEq` bound to your types; `invariant_eq!` and `invariant_ne!`
  require both on the operands.

## Tests

The unit tests are in `src/invariant.rs`. The active tests run in debug builds and in builds with the
feature (`cargo test -p opts-debugging`). The disabled-path test runs only in a release build
without the feature: `cargo test --release -p opts-debugging`.

See [the crate page](../../docs/crates/opts-debugging.md) for the layer and the rules.
