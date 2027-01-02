# Anima 3: World

Part 3 of the [language specification](README.md). Draft, edition `2027`. It builds on [part 1](01-types-and-objects.md), [part 2](02-instances.md) and [part 4](04-time-and-rules.md).

---

## 3.1 Packs

Scripts live in a pack. Its `pack.toml` says what the scripts need:

```toml
[anima]
edition = "2027"                 # the language these files were written for
opts    = "1.4"                  # the oldest host interface that is sufficient
types   = "explicit"             # optional: local variables need types too
uses    = ["sound.play", "display.draw", "weather.read"]

[anima.needs]
"transit" = "2.1"                # other packs, with their oldest version
```

- A pack sees only packs it names in `needs` (`A301`). Circles are an error (`A302`).
- The edition belongs to the pack. Packs of different editions work together, because they meet only through types and functions.
- OPTS checks a pack when it is loaded. A pack with an error is not used, and the message names file and line. The rest of the game starts normally.

## 3.2 When code runs

ADR-0061 names three phases. In the rules, `tick` and `event` are the same: both run inside a simulation step.

| Phase | When | Marked |
| :--- | :--- | :--- |
| `build` | in the editor or while loading; the result is stored | `build` blocks, `build fn`, modules |
| `tick` | in every simulation step, 64 per second by default | everything else |

Code never runs while a picture is drawn, and it does not know how fast pictures are drawn. The 64 steps per second are the default of OPTS, which keeps its simulation step fixed ([performance profiling](../architecture/performance-profiling.md)).

**Inside a tick** the order is fixed:

1. Changes to definitions and options from the last tick take effect. Things that were placed or removed appear and disappear.
2. **The snapshot:** the state of the world at this moment is what everybody sees of foreign things during this tick.
3. Answers, then questions, then events from the last tick arrive.
4. Sequences whose `wait` is over go on, and `on phase` starts where a state was entered.
5. `on when` and `on every` are checked and run.
6. The connections (part 4, section 4.9) are calculated.
7. Operations on the world, such as sounds and weather, are carried out.

Physics runs before all scripts of the tick; scripts see its result and influence the next step. `wait 0.3 s` lasts until the first tick at which at least this time has passed.

Within each step, things take their turn by their identity number, which every thing gets when it is created and which is saved. No result depends on which file or pack was loaded first.

**Loading the map does not matter.** OPTS loads tiles as fast as the computer can, and that differs from one computer to the next. It therefore loads only pictures and sounds. Things with scripts appear and disappear by rules of the simulation, such as the distance to the player in the tick, and in the order of their full names. A thing far away may be without a picture and still work.

**Regular work** has its own reaction:

```text
on every tick { self.speed_filter.add(self.speed) }
on every 0.5 s { self.display.refresh() }
```

`tick.length` is the duration of a step. Whoever adds something up uses it: `self.distance = self.distance + self.speed * tick.length`. A script that counts ticks would run differently on another step rate; the compiler gives a hint when an `on every tick` changes a state without using `tick.length`.

## 3.3 Own parts and foreign things

| | Own parts, for example `self.door_2` or `self.doors[2]` | Foreign things, behind a `Ref` |
| :--- | :--- | :--- |
| Read | yes, the present value; an `out` is calculated when it is read | yes, the value in the snapshot |
| Call functions that only read | yes | yes |
| Call `mut fn` and sequences | yes, at once | no (`A310`): ask a question, or listen to an event |
| Set a definition | as in part 1, section 1.10 | no (`A310`) |
| Pass on | lend it as a parameter | lend it to a plain `fn` or to `rules`, which only read; otherwise as a `Ref` (`A311`) |

- `is some(x)` on an own field or list element gives an own part. Only a `Ref` leads to a foreign thing; there, the name is valid until the next wait, with the limits of the right column.
- `self` can be handed over only as `Ref(self)` (`A312`). Otherwise a part could change its owner while the owner is working.
- `out` values that need each other in a circle are an error (`A313`).
- `new Ticket {}` creates an owned thing at once. Only `world.place(...)` puts it into the world, at step 1 of the next tick.
- **Coupled vehicles** become parts of one train, and then see each other at once, without the one-tick delay of foreign things. **Decided 2026-12-31** (section 3.14, O4). OMSI's trains are lists of cars ([zug](../formats/text/zug.md)).

So a thing can be sure that nobody else changes it in the middle of its own work, and the order of things in a tick cannot change what they see of each other. Two buses that look at each other see the same moment.

## 3.4 Permissions

A function that reaches the world says so with `uses`:

```text
public fn start_storm(strength: 0..1) uses weather.write { ... }
```

- There are two kinds. **Harmless** permissions concern only output and input of the own thing. They stand only in the pack file. All others reach beyond the thing.
- As with `fails`, the second kind must be written for traits and everything `public`: functions, questions, `rules` and `speech` (`A320`). Elsewhere the compiler works it out, through all calls.
- What the scripts use must be in the pack file (`A321`). What stands there without need gives a hint.
- **A trait limits everything that comes with an installed part** (`A322`): each `impl`, each reaction and each of its own parts, not only the functions of the trait. A door in a slot of type `Door` can therefore never change the weather, but it may have a gong.
- A question runs with the permissions of the one who is asked. Whoever offers a question that changes the weather writes `uses weather.write` behind it, and so everybody can see it.
- The game shows the permissions of a pack in plain words before it is used for the first time, and again when an update needs more.
- A pack may contain modules, instances and an `impl` for things of another pack. The game shows this too: "changes: Musterbus 18".
- **Telling or agreeing.** The player is told the permissions of a pack, as above. For `world.spawn` and `traffic.control` the player must also agree, whatever the pack; for everything else the player is only told. **Decided 2027-01-02** (section 3.14, O3).

| Permission | Allows |
| :--- | :--- |
| `sound.play`, `display.draw`, `light.set` | *harmless:* output on the own thing |
| `input.read` | *harmless:* keys and switches that the player uses on the own thing |
| `world.read` | finding and reading foreign things |
| `world.spawn` | placing things in the world and removing them |
| `traffic.control` | signals, closed roads, and `rules` that replace those for right of way |
| `weather.read`, `weather.write` | weather |
| `terrain.write` | terrain, only in the `build` phase |
| `time.read` | time of day and date in the game |
| `people.control` | moving people and making them speak |

There is **no** permission for files, the network, other programs or the clock of the computer, because the language has no functions for them.

## 3.5 Things that exist once

There is one weather and one terrain, but many scripts with wishes. Nobody sets the weather; a script makes a **claim** and holds it as long as it needs it.

```text
struct StormFront {
    state claim: Optional<Claim> = none
}

impl mut StormFront {
    mut fn begin() uses weather.write {
        self.claim = weather.claim(rain: 0.8, wind: 14 m/s, priority: 40)
    }
    mut fn finish() { self.claim = none }        // the claim ends, the next one counts
}
```

- For each value the highest priority counts. Between equal ones, the older claim stays.
- A claim is a thing with an owner. When the owner disappears, the claim ends. Weather cannot get stuck.
- `claim.is_winning(rain)` tells whether it counts at present for this value.
- The player and the map have fixed priorities: map 10, scripts 20 to 80, player 100. Other numbers are an error (`A330`).

## 3.6 The `build` phase

A `build` block creates something that is stored: terrain, planting, placed objects. `build fn` are the functions for it.

```text
build harbour_dam {
    embankment(line: path("dam_axis"), height: 3.5 m)
}

build fn embankment(line: Path, height: m) uses terrain.write {
    terrain.raise(line, height: height, slope: 1 / 1.5)
}
```

- A `build fn` may be called only from `build` code (`A340`), and may not wait, ask or use state (`A341`).
- The result depends only on the parameters, the files of the pack, the seed and the terrain below. The same input gives the same terrain.
- Blocks run one after another: first those of the map, then those of other packs, each in the order of their full names. A later one builds on the result of the earlier ones.
- It is calculated again only when one of these has changed.
- A change made by hand to terrain is a layer of its own on top of the results of the `build` blocks. It stays when a `build` block is calculated again. **Decided 2026-12-31** (section 3.14, O2).

## 3.7 Limits

| Limit | Counted | When exceeded |
| :--- | :--- | :--- |
| Instructions | per thing and tick | fault |
| Depth of calls | 64 | fault |
| Characters in a text, elements in a list | per value | fault |
| Memory of all states | per thing | fault |
| New things, events, questions | per thing and tick | fault |
| Running sequences | per thing | fault |

- A call counts for the thing that calls, also when it goes into a part or reads a foreign thing.
- Counting goes by instructions, never by time. A slow computer gives the same results as a fast one, only fewer pictures.
- `build` has its own, much larger budget.
- The numbers are **not fixed yet**. They come from measurements in proof 1. `anima profile` shows how much a thing uses.
- What a fault does is described in part 4, section 4.3.

## 3.8 Saving

Scripts do not save anything themselves. OPTS can save between any two ticks and continue exactly there. Between ticks there is no half-finished turn (part 4, section 4.1), and nothing lent is kept over a wait (part 1, section 1.11). So a waiting sequence consists of its place, its values, its `Ref`s and the things it owns.

| Saved | Not saved |
| :--- | :--- |
| `state`, and the snapshot of all `out` values | the program |
| the identity number of each thing, and the next free one | |
| running and finished `Async`s and sequences: place, variables, remaining time, result | usual values from the struct |
| open questions, answers and events that have not arrived | |
| changed definitions and options, also those that take effect in the next tick | |
| the past values that a `delayed by` needs | |
| for each `on when`, whether its condition was true; for each `on every`, the remaining time | |
| for `speech`, the pauses and the last sentence | |
| the position of each random generator | |
| claims, with their age | |
| pressures, voltages and temperatures of the connections | |
| fault counters and what is switched off | |

- A `Ref` is saved as the identity number. Numbers are never used twice, so an old `Ref` can never point to another thing. If the thing no longer exists after loading, the `Ref` is empty.
- Numbers are written so that reading them gives exactly the same bits.
- The data forms one section of the session save ([ADR-0011](../adr/0011-session-save-format.md)) with its own version.

**When the script has changed since the save**, OPTS keeps what still fits:

| Change | Effect |
| :--- | :--- |
| new field | its start value |
| removed field | dropped |
| renamed field, part, option, `enum` case or type | kept when it says so: `left_wing: Leaf = new Leaf {} formerly left_leaf` |
| other type | start value, with a message |
| a sequence that has changed, itself or in something it calls | dropped, with a message; an `on phase` begins again from the top |
| a part that no longer exists | dropped, with a message |

A comment or another layout is no change; the compiled program is compared. `at end` of a dropped sequence does not run after loading, because the old program no longer exists.

The same rules apply when a file is saved in the editor while the game runs. The change happens between two ticks. There the old program still exists, and it runs its `at end` before it is exchanged. If the new text has errors, the old program goes on.

*Two things in OPTS do not fit this yet:* the session save writes decimal numbers with the precision of `f32`, and AI traffic is not saved but created anew (ADR-0011, "Consequences"). The first must change for Anima states. Until the second changes, the scripts of AI vehicles start from the beginning after loading.

## 3.9 Chance and repeatability

- `random.chance(30 %)`, `random.between(1 s, and: 4 s)` and `random.pick(list)` draw from the generator of the thing. Drawing changes the generator, so it counts as `mut fn`: a plain `fn`, an `out` and the conditions of rules cannot do it (`A144`).
- **Two seeds.** What belongs to the *character* of a thing, such as the quirks of `condition` and the wraps `noisy` and `failing`, comes from its full name alone and is the same in every drive. What it *does* also depends on the seed of the drive.
- A thing without a name, such as a passenger or a ticket, gets its seeds from the thing that created it and a counter that is saved.
- Each thing has its own generator, so one more car does not change what the others draw.
- The same start, the same inputs and the same version of OPTS give the same drive on the same computer. The [rules on determinism](../architecture/determinism-replays.md) promise no more than this today. AI traffic still shares one generator, so an additional AI vehicle does change the others there.
- Whether whole drives can be recorded and played back is decided in [decision 0071](../../decisions/0071-replay-format.md), which is still open; Anima fulfils what it needs from scripts.

## 3.10 The host interface

What OPTS offers to scripts is in the library `opts`. Its description is itself Anima: traits and functions without a body.

```text
/// The weather at a place.
host module opts.weather since 1.0

/// Rain from dry to cloudburst.
host fn rain(at place: Point) -> 0..1 uses weather.read

/// Fog, as the distance one can see.
host fn visibility(at place: Point) -> m uses weather.read since 1.2
```

- The Rust side and this description are compared by a test. A function that is missing on one side, or has another type, fails it.
- `since` names the version of the interface that brought it. Using something newer than `opts` in the pack file is an error (`A350`).
- **Nothing is removed within an edition.** What is outdated gets `deprecated "use visibility"` and gives a hint.
- Reading gives the value in the snapshot. Operations take effect at the end of the tick (3.2).
- `anima schema` prints the whole interface as JSON: names, types, units, errors, permissions, texts. Editors and AI agents use this instead of guessing.
- Every new feature of OPTS brings its part of this description (Definition of Done, item 12). The columns of the [coverage register](../../dev/language-coverage.md) correspond to it: *reads* are `host fn`, *operations* are `host mut fn`, *options* are options, *phase* is `build` or not.

**What scripts do not get:** access to the Bevy world, to memory, to threads, and to anything that depends on the picture rate.

## 3.11 Tests

```text
test "the left leaf of door 2 opens later" {
    let bus = new "1520"
    let opening = new Async(bus.door_2.open)
    opening.execute()

    wait 0.2 s
    expect bus.door_2.as(SwingDoor).right_leaf.position > 0
    expect bus.door_2.as(SwingDoor).left_leaf.position.near(0, margin: 0.001)

    try opening.request()
    expect bus.door_2.is_open()
}

test "a blocked door reports it" {
    let door = new SwingDoor {}
    world.provoke(door.open, error: new DoorBlocked { by: "passenger" })
    expect door.open() fails DoorBlocked
}
```

- A test is a sequence with a small world of its own. It has no picture and no sound, and time runs as fast as the computer allows.
- `new "1520"` creates the named car for this test. `.as(SwingDoor)` looks at the struct that is really installed; the test fails if it is another one. Only tests have this (`A360`), because other code must work with every door.
- The function that creates a thing owns it. A test may therefore call everything on its things.
- `expect` needs a `bool` and shows the values of both sides when it fails. `expect ... fails` waits for an error.
- An error that reaches the end of the test makes it fail.
- `world.weather(rain: 0.8)`, `world.time(7 h)` and `world.seed(5)` set up the surroundings. `world.provoke` makes the next call of a function report an error. Without them, it is dry, noon, seed 1.
- `anima test` runs the tests of a pack and gives an exit code. Tests are not part of the loaded pack.

## 3.12 Tools

| Command | Does |
| :--- | :--- |
| `anima check` | all errors and hints, as text or as JSON |
| `anima format` | the one official form |
| `anima test` | the tests |
| `anima explain` | where a value or a decision comes from |
| `anima schema` | the interface as JSON |
| `anima profile` | budget and memory for each thing |

They use the same code as the game and the editor.

## 3.13 Grammar of this part

The notation and the missing names are those of [part 1](01-types-and-objects.md).

```text
element    += host | testblock | "build" name block
signature  += uses?                                    // behind "fails"; also question, rules, speech
uses        = "uses" name "." name ("," name "." name)*
fn         += "build" "fn" name "(" parameters? ")" uses? block
field      += field "formerly" name                    // a part, an option or a field
case        = TypeName ("(" parameters ")")? ("formerly" TypeName)?   // the Case of part 1, section 1.7, with a renamed case
renamed     = TypeName ("formerly" TypeName)?          // in place of TypeName in struct, enum and error
on         += "on" "every" ("tick" | expression) block
pack_toml   = "[anima]" key-values                     // TOML, not Anima: edition, opts, types (optional), uses (a list of permissions);
            // "[anima.needs]" lists other packs with their oldest version. Keys as in section 3.1.

host        = "host" "module" path since
            | "host" signature since? deprecated?
since       = "since" version
deprecated  = "deprecated" text

testblock   = "test" text block
new        += "new" text record?                       // in tests
statement  += "expect" expression ("fails" path)?
```

## 3.14 Open

| # | Question | Tendency |
| :--- | :--- | :--- |
| O1 | The numbers of all limits | Decided 2027-01-02: the numbers wait for the measurements of proof 1 ([ADR-0061](../adr/0061-anima-language.md), Acceptance; `anima profile`, section 3.7; [decision 0097](../../decisions/0097-owner-decisions-2027-01-02-anima-editor-and-assets.md)) |
| O2 | What happens to terrain that somebody changed by hand after a `build fn`? | Decided 2026-12-31: the change by hand is its own layer on top and stays (section 3.6) |
| O3 | Must the player agree to permissions, or only be told? | Decided 2027-01-02: told; for `world.spawn` and `traffic.control` the player also agrees, whatever the pack (section 3.4; [decision 0097](../../decisions/0097-owner-decisions-2027-01-02-anima-editor-and-assets.md)) |
| O4 | Is one tick of delay for foreign things noticeable, for example when coupling vehicles? | Decided 2026-12-31: coupled vehicles become parts of one train and then see each other at once (section 3.3) |
| O5 | Larger changes between versions than `formerly` can express | Decided 2027-01-02: no `migrate` block until a pack needs one ([decision 0097](../../decisions/0097-owner-decisions-2027-01-02-anima-editor-and-assets.md)) |
