# Fuzz targets (cargo-fuzz)

libFuzzer targets for the untrusted OMSI readers. This directory is its own Cargo
workspace (`[workspace]` in `fuzz/Cargo.toml`) and is excluded from the root
workspace (`exclude = ["fuzz"]`), so the normal build, `cargo test --workspace` and
the gate never compile it. Fuzz targets are not part of the gate.

## Targets

| Target | Reader | Crate |
| :--- | :--- | :--- |
| `x_parse` | text DirectX `.x` mesh (`parse_x`) | `opts-omsi-binary` |
| `bus_parse` | `.bus` vehicle manifest (`BusManifest::parse_bytes`) | `opts-omsi-vehicles` |
| `sli_parse` | `.sli` spline profile (`SplineProfile::parse`) | `opts-omsi-scenery` |
| `hof_parse` | `.hof` depot and route file (`HofFile::parse_bytes`) | `opts-omsi-vehicles` |
| `o3d_parse`, `map_tile_parse`, `map_terrain_parse` | binary and map readers | see `fuzz_targets/` |

Each target feeds arbitrary bytes to one reader and discards the result. A panic,
an abort (including an allocation failure) or a timeout is a finding. The count
bound of OPTS-005 means a huge file-supplied count must fail cleanly without a large
allocation.

## Seeds

`seeds/<target>/` holds the hand-written seeds committed to the repository. They are
synthetic text in each reader's format, written for this project. The valid samples and
their truncations are the in-code fixtures of `crates/opts-omsi/tests/truncation_parsers.rs`
(and `crates/opts-omsi/tests/fuzz_parsers/samples.rs`). The `huge_*` seeds replace one
count with `4000000000`. No OMSI file, script or asset text is in them.

`seeds/` is used instead of `corpus/` because `fuzz/corpus/` and `fuzz/artifacts/` are
git-ignored: they are where the fuzzer writes its grown corpus and crash artifacts.

## Running

Needs cargo-fuzz and a nightly toolchain. Every cargo call goes through the shared build
lock, `scripts/locked.py` (CLAUDE.md section 4). Run from `fuzz/`, with `$SCRATCH` set to a
scratch folder outside the repository:

```sh
python3 ../scripts/locked.py cargo +nightly fuzz build x_parse
mkdir -p $SCRATCH/corpus/x_parse $SCRATCH/artifacts
cp seeds/x_parse/* $SCRATCH/corpus/x_parse/
python3 ../scripts/locked.py cargo +nightly fuzz run x_parse $SCRATCH/corpus/x_parse -- \
  -max_total_time=60 -artifact_prefix=$SCRATCH/artifacts/
```

The first corpus directory receives the new inputs, so it must be the scratch copy.
Replay a crash with `python3 ../scripts/locked.py cargo +nightly fuzz run x_parse <crash-file>`.
