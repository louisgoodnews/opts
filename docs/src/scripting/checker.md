# The OPTS Script Checker

The checker reads one script after parsing and decides whether it may run. It finds type
errors, names the script does not know, host calls its kind does not own, and writes to fields
that are not declared outputs. A script that passes lists its handlers and the outputs it
writes. A script that fails returns every problem, each with a file, line, column and code.

The checker lives in the crate `opts-script-lang` (layer L2, no engine dependency), in
`crates/opts-script-lang/src/check/`. Its entry point is `opts_script_lang::check(file, &script)`.
Strategy item T2 and decisions D1 to D8 are in
[OPTS-219](../../dev/research/opts-scripting/219-strategy.md); this page describes what the
checker does now.

## For script authors

### Reading a diagnostic

A diagnostic has the form `file:line:column: CODE: message`, for example:

```text
lamp.script:3:10: C004: `board_next` belongs to vehicle scripts; this script is object
```

The line and column point at the name that is wrong. Fix every diagnostic before the script can
run; a script with any diagnostic is not started.

### Codes

| Code | Meaning | Typical cause |
| :--- | :--- | :--- |
| C001 | Type mismatch | A value of one type used where another is needed: a non-`bool` condition, a `let` with the wrong unit, an operator on the wrong pair. |
| C002 | Unknown name | A name no `let`, handler or host global defines; a host function used without `(...)`. |
| C003 | Unknown member | A field or method the object does not have; a field read from a plain value. |
| C004 | Not owned | A host name that belongs to another script kind (for example `board_next` in an `object` script). |
| C005 | Not an output | An assignment to a host field that is read only, or to a field the kind does not declare as an output. |
| C006 | Argument mismatch | A call with the wrong number of arguments, or an argument of the wrong type. |
| C007 | Unknown type | A `let` annotation that is not `int`, `float`, `bool`, `string`, `kmh`, `m`, `s` or `EUR`. |
| C008 | Duplicate name | A name declared twice in one block, or the same `on` handler written twice. |

The lexer and parser codes (`L` and `P`) come before the checker runs; a script with one of
those is never checked.

### Types

- `int`, `float`, `bool`, `string`, and quantities with a unit: `kmh`, `m`, `s` and `EUR`.
  Write a quantity as a number and a unit, `50 kmh`.
- A `let` without a type takes the type of its value (inference). A `let` with a type must
  have a value of that type.
- `int` and `float` do not mix (decision [0076](../../decisions/0076-integer-float-strict.md)): write
  `2.0` where a `float` is expected. No conversion is implicit: a unitless number is not a speed,
  and `0` is not `0 kmh`. Write `self.speed == 0 kmh`.
- Quantities add and subtract only with the same unit, scale by a number, and compare with the
  same unit. A quantity divided by a quantity of the same unit is a `float`.
- `%` works on `int` only. `and`, `or` and `not` work on `bool` only.

### Kinds and what they own

A script declares its kind in its first line: `script object`, `script vehicle` or
`script person`. The checker rejects every host name that the kind does not own, with `C004`.

| Name | Kinds | What it is |
| :--- | :--- | :--- |
| `print(value)` | all | Writes one line to the output panel. |
| `ctx.step` | all | The fixed-step index, an `int`. |
| `ctx.dt` | all | The step length, in `s`. |
| `self.name` | object | The object's name, read only. |
| `self.lit` | object | A `bool` output. Assigning it is allowed. |
| `self.speed` | vehicle | The speed, `kmh`, read only. |
| `self.throttle` | vehicle | A `float` output. |
| `self.board_next(m, s, EUR)` | vehicle | A function, returns nothing. |
| `self.position` | person | Read only, not yet typed. |
| `self.walk_toward(…, string)` | person | A function, returns nothing. |
| `world` | vehicle, person | The world handle. |
| `world.nearest(…)` | vehicle, person | Returns an untyped value. |

The table is a stand-in for the per-object manifest that OPTS-223 will define. Until then, the
set of names and their owners is written in `crates/opts-script-lang/src/check/host.rs`.

### Declared outputs

A script may assign only fields the host marks as writable for its kind. The checker records
the outputs each script writes; the result is in the `outputs` list of [`Checked`]. Anything
else that a script writes is rejected with `C005` or `C004`.

### Handlers

A script declares `on spawn` and `on tick(ctx)`. Each handler may appear once (`C008` for a
second one). The checker returns the handlers in source order as `spawn` and `tick`.

## For developers

### Pipeline

1. `parse(file, source)` returns a `Script` or lexer and parser diagnostics. The checker never
   runs on a tree the parser rejected.
2. `check(file, &script)` declares the state (`let` outside handlers) in scope 0, then checks
   each handler in its own scope. `ctx` is declared as the handler's parameter.
3. The result is `Ok(Checked)` with no diagnostics, or `Err(Vec<Diagnostic>)` with every
   diagnostic in the order the passes found them.

### Module layout

| Module | Holds |
| :--- | :--- |
| `check/mod.rs` | `check`, `Checked`, the `Checker` state, scopes, `expect` (the type-fit helper). |
| `check/ty.rs` | `Ty` and `Recv`: the types, what each accepts, how each is written in messages. |
| `check/host.rs` | `ITEMS`, the host catalogue: each name, its receiver, its owners and its signature. |
| `check/expr.rs` | Expression types, names, fields, calls and argument checks; `host_item` does the ownership check. |
| `check/ops.rs` | Unary and binary operator rules, as pure functions where possible. |
| `check/stmt.rs` | Bindings, assignments, conditions, blocks and handlers. |

### Adding a host name

Add one `Item` to `ITEMS` in `host.rs`. Give it the receiver it hangs off (`Recv::Global`,
`SelfRef`, `World` or `Context`), the owning kinds (an empty list means every kind) and a
signature: `Sig::Field { ty, writable }` or `Sig::Method { params, ret }`. `Ty::Unknown` as a
parameter accepts any value. Then add a fixture under `tests/fixtures/check/` if the rule is new
and a row in `tests/check_fixtures.rs`.

### Adding an error code

Add a variant to `ErrorCode` in `src/diagnostic.rs` with its `C0nn` string in `as_str`, and a
row in the table above. Codes are stable; never reuse a number.

### Tests

`crates/opts-script-lang/tests/check_fixtures.rs` holds:

- A1: the lamp script checks and lists `spawn` and `tick`, and its output `lit`.
- The good fixtures pass under their own kinds, with their outputs.
- The vehicle fixture declared as an object is rejected only by ownership (`C004`).
- Every bad fixture under `tests/fixtures/check/` gets its code at its line and column. A second
  test fails when a fixture file is missing from the table, or the table names a file that is not
  on disk.

Run them through the lock wrapper, one build at a time:
`python3 scripts/locked.py cargo test -p opts-script-lang --no-fail-fast`.

## Not in this slice

- Handler-level rules for events, `match`, `emit` and extension commands. The parser rejects
  these already (`P003`).
- A typed `Option` result for `world.nearest`; it returns an untyped value for now.
- Numeric literals in unit positions beyond `kmh`, `m`, `s` and `EUR`.
- Runtime checks: division by zero, the instruction budget and faults belong to the bytecode
  VM (OPTS-222), not to this checker.
- The manifest of declared outputs and inputs per object (OPTS-223).
- The editor's problems list, which reads these diagnostics (OPTS-224 and the later editor issues).
