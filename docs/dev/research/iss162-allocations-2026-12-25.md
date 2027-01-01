# OPTS-162: allocations per traffic step (measured)

| Metadata | Value |
| :--- | :--- |
| Issue | [OPTS-162](../../planning/issues/tasks/OPTS-162-perf-allocation-per-step.md), milestone M-0191 |
| Status | Measurement. No simulation code changed. |
| Base | `cb9d6e43` (no allocation change made for OPTS-162 before this count) |
| Earlier desk research | [iss162-178-sim-data-structures-2026-12-23](iss162-178-sim-data-structures-2026-12-23.md) §2 |

## Method

The `traffic_step` Criterion harness cannot count allocations by itself. No allocator was added to any
target and no dependency was added: the count comes from **Valgrind 3.22.0 DHAT**
(`--tool=dhat --num-callers=30`), which intercepts the system allocator from outside.

The driver was a temporary, uncommitted example (`crates/opts-benchmark/examples/iss162_probe.rs`):
the constants, `world()` and `obstacles()` copied from `benches/traffic_step.rs`, and this `main`:

```rust
let mut w = world(agents);
w.step(DT); // the bench's untimed warm step
for _ in 0..steps {
    w.step(DT);
}
```

Built with `CARGO_PROFILE_RELEASE_DEBUG=2 cargo build --release -p opts-benchmark --example iss162_probe`.
Each size ran with `steps = 0` and `steps = 64`; per step = (total at 64 − total at 0) / 64, so world
construction and the warm step cancel. A "block" is one heap allocation **or reallocation** (a growing
`Vec` counts once per growth). No game run.

## Scenario

As `traffic_step`: seed 183, parallel 2 km straight roads 10 m apart, one agent every 20 m
(100 per road: 1k, 5k, 10k agents on 10, 50, 100 lanes), speed 10 m/s, 50 standing obstacles
(50 phantoms per step), `dt` = 1/64 s. No events and no despawns occurred.

## Result (before any change)

| Agents | Blocks per step | Bytes requested per step |
| :--- | :--- | :--- |
| 1,000 | 1,181.5 | 479,549 |
| 5,000 | 5,646.1 | 2,153,062 |
| 10,000 | 11,225.3 | 4,245,208 |

The first step after the warm step (1,000 agents) made 1,166 blocks and 479,300 bytes. A repeated
`steps = 64` run at 1,000 agents gave identical totals. Fractions come from the lane-change pass,
which does not evaluate the same number of agents on every step.

## Allocation sites

Paths are under `crates/opts-traffic/src/`. Values are blocks per step (bytes per step).

| Site | 1k | 5k | 10k |
| :--- | :--- | :--- | :--- |
| `agent/gaps.rs:10` `lookahead`, one `vec!` per agent and phantom (from `step.rs:28` and `lanechange/mod.rs:159`) | 1,065.5 (17,048) | 5,128.1 (82,050) | 10,206.3 (163,300) |
| `obstacles/footprint.rs:20` `arc_samples`, 10 per lane (`Vec` growth), from `obstacles.rs:92` | 100 (about 327 kB) | 500 | 1,000 |
| `obstacles.rs:120` growth of `phantoms` | 5 | 5 | 5 |
| `obstacles.rs:89-93` `grids` outer `Vec` | 3 (896) | 5 (3,968) | 6 (8,064) |
| `agent/step/accel.rs:13-15` `accels`, `desired`, `blocked` | 3 (17,850) | 3 (85,850) | 3 (170,850) |
| `agent/step.rs:28` `looks` outer `Vec` | 1 (25,200) | 1 (121,200) | 1 (241,200) |
| `agent/step.rs:31` `signal` | 1 (16,800) | 1 (80,800) | 1 (160,800) |
| `agent/step.rs:37` `held` | 1 (1,050) | 1 (5,050) | 1 (10,050) |
| `agent/step/accel.rs:62` `travel` | 1 (8,400) | 1 (40,400) | 1 (80,400) |
| `agent/step.rs:55` `ids` | 1 (8,400) | 1 (40,400) | 1 (80,400) |

Each column adds up to the total (the rows are rounded). `arc_samples` bytes at 5k and 10k are
1,636,800 and 3,273,600; `phantoms` stays at 56,544.

**Top three by blocks:** `gaps.rs:10`, `obstacles/footprint.rs:20`, then `obstacles.rs:120` (5, at
1k; at 10k the `grids` `Vec` at `obstacles.rs:93` makes one more).
**By bytes** `arc_samples` is first by far: 327,360 of 479,549 bytes at 1,000 agents (68 %) and
3,273,600 of 4,245,208 at 10,000 (77 %).

## Reading

- About one block per agent comes from `lookahead`; reusing its output buffers removes most calls.
- `arc_samples` is rebuilt for every lane on every step with an obstacle, although it depends only on
  the lane length. It is most of the bytes.
- The other sites are a fixed number of blocks per step.

## Open

- Count per bake (`crates/opts-bevy-instancing/src/bake.rs`): not measured, this harness has no bake.
- Count after the buffer reuse, and the p50/p99 check of the traffic bench: the fix is not started.
- Allocator decision: not taken.
- The scenario has long straight lanes, so `lookahead` never grows its list, and no timeout or routing
  allocation shows. A map with short, branching lanes will count higher.
