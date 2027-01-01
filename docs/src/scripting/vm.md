# The OPTS Script VM

The VM runs a script that the checker accepted. It lives in the crate `opts-script-lang`
(layer L2, no engine dependency), in `crates/opts-script-lang/src/vm/`. Strategy item T3 and its
acceptance tests A2 and A3 are in [OPTS-219](../../dev/research/opts-scripting/219-strategy.md)
and [OPTS-222](../../planning/issues/tasks/OPTS-222-bytecode-compiler-and-vm-derived-from-opts-sim-count-based-budget-per.md).

## Pipeline

1. `parse`, then `check`, then `compile(file, &script)` returns a `Program`: one init chunk for the
   state `let`s and one hook chunk per `on` block.
2. `Runtime::new(program, entity, budget)` runs the init chunk and creates the instance.
3. `spawn()` runs `on spawn` once; `tick(Frame { step, dt })` runs `on tick` for one step.

## Rules at run time

- **Budget.** Each handler call may run `budget` instructions. An instruction runs only while fewer
  have run in that call, so a loop with no exit stops after exactly `budget` instructions. The
  count does not depend on the machine: the same script with the same budget runs the same count.
- **Buffered writes.** A call works on a copy of the state. Its writes to `self.lit` and its
  `print` lines are buffered and applied in order only when the call finishes.
- **Fault isolation.** A division by zero, an integer overflow or an exhausted budget aborts that
  call. The state and outputs stay as they were before it, one `RunFault` is kept with the entity,
  the handler, the file, the line and the column, and the other handlers keep running.
- **Disabling.** A handler that faults three times in a row is disabled (`Runtime::disabled`). A
  call that finishes resets the count. Exhausting the budget counts as a fault.
- **No mixing.** `int` and `float` do not mix (decision 0076). An operation with one of each, or a
  `float` declaration or variable given an `int`, is the fault `int and float do not mix`; the
  state keeps its last good value. The checker should reject such a script first; the VM does not
  convert values. `and` and `or` evaluate the right side only when the left does not decide the
  result.

## Host surface

Only the object kind has host items in this slice: `ctx.step`, `ctx.dt`, `self.name`, `self.lit`
(writable), and `print`. A vehicle or person host item compiles to an `Unsupported` diagnostic
until the owners decide the surface (OPTS-246). The checker still runs before the VM, so host items
of another kind never reach the compiler.
