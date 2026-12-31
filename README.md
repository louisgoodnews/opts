# 🚌 OPTS — Open Public Transport Simulator

OPTS is a free, open-source public transport simulator written in **Rust** on the **Bevy** engine. Its first goal is to load, natively and from files you already own, the assets of the bus simulator **OMSI 2** — vehicles, scenery, maps and timetables — and run them in a modern engine.

> 🚧 **Status: early development — a runnable prototype, not a release.** `opts-game` starts, finds your OMSI 2 installation (or asks for it), lists your maps and vehicles, loads a map with terrain, roads, scenery, sky and parked vehicles, and lets you drive a vehicle whose original OMSI scripts run: animations, lights, doors, indicators and the cockpit's clickable controls respond. AI cars drive along the road lanes around you in a simple form (they stop at red lights, take turns at crossings and change lanes), pedestrians walk the footpaths, articulated buses bend through curves, and you can pick a vehicle's repaint. Passengers board and alight at stops (first slice, M-0101), bus stops show timetable departures (M-0099), and sound runs in first slices (M-0027, M-0139, M-0140, M-0102); the cash desk, passenger journey routing and sound announcements are still open, and some OMSI meshes whose vertex data is scrambled still cannot be shown. Format specifications remain drafts. Two new phases have research and strategy written and no product code yet: a Blender-based content toolkit for agents (phase 21, [M-0201](docs/src/roadmap/phase-21/M-0201.md)) and an OPTS scripting language with a built-in editor (phase 22, [M-0202](docs/src/roadmap/phase-22/M-0202.md)). See the [roadmap](ROADMAP.md) and the [BOARD](docs/planning/BOARD.md) for what is in flight.

## ✅ What works today

| Area | State |
| :--- | :--- |
| **Parsers** (`opts-omsi`, re-exported by `opts-core`) | `.o3d`, `.x`, `.sco`, `.sli`, map tiles, terrain, water, `.bus`, `model.cfg`, `paths.cfg`, `.org`, money, humans, `.cti`, `keyboard.cfg`, constfiles and varlists |
| **World** | tile streaming, terrain with layered ground shader, roads and spline attachments, sky from the map's environment, text textures on signs and stops, parked vehicles |
| **Vehicles** | kinematic/dynamic driving, wheels, cockpit/chase/passenger/free-roam cameras, driver character, articulated buses (trailing segments follow the leader, joint angle drives the bellows), repaint selection (`.cti`, `--livery`) |
| **Scripts** (`opts-sim`) | OMSI `.osc` script VM (compiles all 6,062 scripts of the reference corpus), driving mesh animation, lights, light maps, OMSI key bindings and cockpit hot-spots |
| **Tooling** | `opts-cli` remote control of a running game, hot reload of changed assets, F1 bug reporting, `opts-tools inspect` |
| **AI traffic** | cars from the map's AI list follow the road lanes and keep their distance (`--traffic N`); vehicles stop at traffic lights, follow priority rules and right before left, and change lanes gently |
| **Pedestrians** | walkers on the footpath lanes of splines and objects, with gait animation (`--pedestrians N`); boarding at stops is a first slice (M-0101); crossings and signals not yet |
| **Timetables** | route, timetable and IBIS data layer; bus-stop displays show the next departures; circuits by day type and night (M-0099, `f16375bc`; M-0155, `4cd96cd1`) |
| **Passengers** | first slice (M-0101): door state, boarding and alighting at stops, tickets; a free drive boards anyone whose destination the stop serves (M-0152, `7e465ce7`); cash desk open |
| **Sound** | sound engine with buses and the Audio settings (M-0027); scenery and AI sounds and the player's engine loops are first slices (M-0139, M-0140, M-0102); announcements and force feedback open |
| **Not yet** | passenger journey routing, the cash desk, sound announcements and force feedback, tile mesh LOD, packaged releases |

## 🚀 Running it

OPTS never ships OMSI content: you need your own OMSI 2 installation.

```sh
cargo run -p opts-game                          # asks for the OMSI folder on first start
cargo run -p opts-game -- --omsi-path "/path/to/OMSI 2"
```

The installation is also found through `$OMSI_PATH` and the default Steam folders. Developer switches are listed in the [developer switches reference](docs/src/contributing/developer-switches.md). The Rust toolchain is pinned in [`rust-toolchain.toml`](rust-toolchain.toml); the engine is **Bevy 0.20** (on `master` since 2026-10-11, [M-0047](docs/src/roadmap/phase-5/M-0047.md)). The repository is hosted on GitHub, and the CI workflows in `.github/workflows/` run on every branch and pull request: Linux (format, Clippy, tests, Rustdoc, roadmap and structure checks), Windows, macOS, the hardware-target cross-check and the documentation links. Merges are decided by the local CI, [`scripts/local-ci.sh`](scripts/ci/README.md), not by GitHub CI. The current state of `master` is on the [Actions page](https://github.com/louisgoodnews/opts/actions). The docs site is live on GitHub Pages ([M-0052](docs/src/roadmap/phase-5/M-0052.md), [M-0000](docs/src/roadmap/phase-0/M-0000.md)).

## 📖 Documentation first

OPTS follows *Documentation-Driven Development*: the specification is written before the code. The book lives in [`docs/`](docs/src/SUMMARY.md) (mdBook; build with `mdbook build docs`). Good starting points:

| I want to… | Read |
| :--- | :--- |
| understand the goals | [Introduction](docs/src/introduction.md), [Vision](docs/src/vision.md) |
| see the plan | [`ROADMAP.md`](ROADMAP.md), [book copy](docs/src/roadmap/README.md) |
| read the format specs | [Formats overview](docs/src/formats/overview.md) |
| know the legal ground rules | [ADR-0002: Clean-Room Policy](docs/src/adr/0002-clean-room-policy.md) |
| contribute | [`CONTRIBUTING.md`](CONTRIBUTING.md), [`CODE_OF_CONDUCT.md`](CODE_OF_CONDUCT.md) |

Format specifications cover every OMSI 2 file type found in the reference corpus. The two mesh formats (`.o3d`, `.x`) are 🟢 verified by mutation tests in OMSI; the others are 🟡 drafts whose structure is verified against a large installed corpus while the meaning of some fields still needs behavioural tests and maintainer review.

## ⚖️ Legal position

OPTS **does not distribute** any OMSI 2 file or asset. It only reads files you own. The formats are documented by black-box observation and public documentation; OMSI's executables are never disassembled or decompiled, and community tool source code is never copied. Details and limits: [ADR-0002](docs/src/adr/0002-clean-room-policy.md). That document is not legal advice.

## 🧱 Workspace

The workspace has 131 crates. The table lists the main ones; the full dependency graph and the layer of each crate are in the [crate graph](docs/src/architecture/crate-graph.md).

| Crate | Role |
| :--- | :--- |
| `opts-core` | temporary facade over `opts-omsi` and `opts-l10n`; it has no code of its own |
| `opts-omsi` | legacy OMSI 2 file readers, a leaf adapter that engine crates do not use directly |
| `opts-model` | the native OPTS content model and its TOML form |
| `opts-importer` | turns legacy OMSI content into the native model; the only crate that knows both |
| `opts-sim` | vehicle physics, articulated-segment kinematics, pedestrians and the OMSI script VM (no Bevy dependency) |
| `opts-traffic` | AI road traffic: lane graph from OMSI paths, car following, conflict zones, right of way, lane changes (no Bevy dependency) |
| `opts-bevy` | Bevy integration: asset loaders, world and vehicle rendering, script bridge, camera, control protocol server, hot reload |
| `opts-gui` | Material Design 3 widget library for Bevy UI |
| `opts-game` | the game executable: menus, map and vehicle selection, in-game world |
| `opts-catalogue` | scans an installation into a map/vehicle catalogue |
| `opts-cli` | command-line client that remote-controls a running game |
| `opts-tools` | file inspection tools |
| `opts-logging` | logging setup and log files |

## 🤝 Contributing and licence

Contributions are welcome under the rules in [`CONTRIBUTING.md`](CONTRIBUTING.md). OPTS is dual-licensed under **MIT OR Apache-2.0** ([`LICENSE-MIT`](LICENSE-MIT), [`LICENSE-APACHE`](LICENSE-APACHE)).
