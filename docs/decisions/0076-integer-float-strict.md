# 0076: Arithmetic and comparison between `int` and `float` are errors; script authors write `2.0`

| Field | Value |
| :--- | :--- |
| **Status** | accepted |
| **Date** | 2026-12-27 |
| **Decided by** | decision agent (owner delegation, 2026-12-27), on the OPTS-246 item 1 options |
| **Scope** | OPTS-221 (checker, `opts-script-lang`), OPTS-222 (VM), the language rule in `docs/dev/research/opts-scripting/216-language-design.md` §1 |

## Context

The checker (OPTS-221, commit `11d04e13`, in `master` through `201260ec`) widens an
`int` to a `float` in arithmetic, in comparisons, in division and in `let` and
assignment (`ops.rs:72`, `:84`, `:103`; `ty.rs:58`). The trigger is the fixture
`tests/fixtures/good/vehicle_limit.script:8`: `-(1.5 - 2) * 3 / 4`.
The accepted design rule 216 #1 says "No implicit conversion between `int`, `float`,
`bool` and text". `checker.md` lines 49-50 allow the widening as an exception.

## Options

- **(a) Keep the widening.** Code exists. Rule 216 #1 must change, and so must `checker.md`.
  A typo such as `2` for `2.0` is not caught.
- **(b) Strict.** No mixing. Literals and values must have the same numeric type; the
  fixture is written with float literals. Rule 216 #1 stays as written.
- **(c) Widen literals only.** `2` is read as `2.0` only when a literal meets a float;
  variables stay strict. Authors must learn two rules.

## Decision

Option (b). `int` and `float` do not mix in arithmetic, comparison, division or
assignment. The checker reports an error, and the message suggests the float literal
(for example "write `2.0`"). The fixture becomes `-(1.5 - 2.0) * 3.0 / 4.0`.

## Reason

- A script author sees one rule: the numeric type of a value is the type of its
  literal. Reading `2` and `2.0` the same way is the thing that makes a script hard to
  predict.
- Option (c) gives two rules to learn for a saving of one character per literal.
- Rule 216 #1 is the accepted design. Keeping it avoids a change to the language
  contract that the design has not argued for.

## Consequences

- Follow-up in OPTS-221 (checker): remove the `int`-`float` branch in `ops.rs`
  (`number_result`, comparison, division) and in `ty.rs` `accepts`; add the error
  message; add a test that `2` where `float` is required is rejected.
- `tests/fixtures/good/vehicle_limit.script:8` is rewritten with float literals;
  `check_fixtures.rs:54` keeps the expected value and the fixture name.
- `docs/src/scripting/checker.md` lines 49-50 lose the exception.
- OPTS-222 (VM): no mixed-type opcode is needed. Any opcode that was planned for
  widening is dropped.
- Scripts already in the repository: the `.script` fixtures under
  `crates/opts-script-lang/tests/fixtures/` (good, bad and check folders). The trigger
  named in the research note is `good/vehicle_limit.script`. The other fixtures were not
  read for mixing on 2026-12-27; the OPTS-221 follow-up runs `check_fixtures` and fixes
  any new error.

## Alternatives considered

- (a) and (c) as above.
