//! Criterion benchmark of the script VM's dispatch cost (OPTS-237, desk note 2026-12-23 §3.4).
//!
//! The script is synthetic and written here (no OMSI text is read or copied, ADR-0002). Each
//! variant is one `{frame}` block with [`UNITS`] copies of one unit, run on [`ENGINES`] forked
//! engines by one 1/64 s frame. The variants differ in one thing:
//!
//! - `load_store`: `(L.L.a) (S.L.a)`, the cheapest pair (one load, one store), no arithmetic.
//!   Its time per op is the bare dispatch cost of the loop.
//! - `arithmetic`: load, constant, multiply, curve lookup, store (5 ops). The base unit.
//! - `arithmetic_call`: the base unit with one `(M.L.bump)` call in front. The macro body
//!   (`1 (S.L.n)`) is two ops and counts in the op total.
//! - `arithmetic_string`: the base unit with one string load and store (2 ops, allocating).
//!
//! Every engine is forked from a template outside the timed part, and the engines are dropped
//! outside it too. The throughput is the number of executed ops per frame over all engines, so
//! the reported `ns` per element is the time per op. Run with
//! `cargo bench -p opts-benchmark --no-default-features --features physics --bench script_vm`.

use std::hint::black_box;

use criterion::{criterion_group, criterion_main, BatchSize, Criterion, Throughput};
use opts_sim::script::{Curve, ScriptEngine};

/// The fixed tick of the game (64 Hz).
const DT: f32 = 1.0 / 64.0;
/// Forked engines per frame: the scripts of 1,000 vehicles.
const ENGINES: usize = 1_000;
/// Copies of the unit in the frame block. 64 units make 128 to 320 ops per engine per frame.
const UNITS: usize = 64;
/// The bench variants: name and unit text (OSC tokens, one unit per line of the block).
const VARIANTS: [(&str, &str); 4] = [
    ("load_store", "(L.L.a) (S.L.a)"),
    ("arithmetic", "(L.L.a) (C.L.k) * (F.L.c) (S.L.a)"),
    (
        "arithmetic_call",
        "(M.L.bump) (L.L.a) (C.L.k) * (F.L.c) (S.L.a)",
    ),
    (
        "arithmetic_string",
        "(L.L.a) (C.L.k) * (F.L.c) (S.L.a) (L.$.s) (S.$.t)",
    ),
];
/// The text of the string variable read and written by the string variant.
const STRING_VALUE: &str = "a string of some length";

/// Source of the synthetic script: the macro `bump` and one `{frame}` block of [`UNITS`] units.
fn script(unit: &str) -> String {
    let mut src = String::from("{macro:bump}\n1 (S.L.n)\n{end}\n{frame}\n");
    for _ in 0..UNITS {
        src.push_str(unit);
        src.push('\n');
    }
    src.push_str("{end}\n");
    src
}

/// The template engine of one variant: compiled once, with its constant and curve.
fn template(unit: &str) -> ScriptEngine {
    let (mut e, diagnostics) = ScriptEngine::from_sources(&[("script_vm.osc", &script(unit))]);
    assert!(
        diagnostics.is_empty(),
        "the synthetic script must compile: {diagnostics:?}"
    );
    e.consts_mut().set_scalar("k", 1.000_1);
    e.consts_mut().set_curve(
        "c",
        Curve::new(vec![(0.0, 0.0), (1.0, 1.0), (10.0, 5.0), (100.0, 40.0)]),
    );
    e
}

/// A fork of `t` with its variables set: forks start with zeroed variables.
fn fresh(t: &ScriptEngine) -> ScriptEngine {
    let mut e = t.fork();
    e.set("a", 1.0);
    e.set_string("s", STRING_VALUE);
    e
}

/// Ops executed by one frame of one engine of the variant (untimed; the same for every engine).
fn ops_per_frame(t: &ScriptEngine) -> u64 {
    let mut e = fresh(t);
    let before = e.ops_executed();
    e.run_frame(DT, false);
    e.ops_executed() - before
}

fn script_vm(c: &mut Criterion) {
    let mut group = c.benchmark_group("script_vm_frame");
    for (name, unit) in VARIANTS {
        let t = template(unit);
        let ops = ops_per_frame(&t);
        assert!(ops > 0, "{name}: the frame block ran no op");
        group.throughput(Throughput::Elements(ops * ENGINES as u64));
        group.bench_function(name, |b| {
            b.iter_batched_ref(
                || (0..ENGINES).map(|_| fresh(&t)).collect::<Vec<_>>(),
                |engines| {
                    for e in engines.iter_mut() {
                        e.run_frame(DT, false);
                    }
                    black_box(engines);
                },
                BatchSize::PerIteration,
            );
        });
    }
    group.finish();
}

criterion_group!(benches, script_vm);
criterion_main!(benches);
