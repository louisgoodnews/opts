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

| Phase | When | Marked |
| :--- | :--- | :--- |
| `build` | in the editor or while loading; the result is stored | `build fn`, modules, usual values of fields |
| `tick` | in every simulation step, 64 per second by default | everything else |

Code never runs while a picture is drawn, and it does not know how fast pictures are drawn.

**Inside a tick** the order is fixed:

1. Changes to definitions and options from the last tick take effect.
2. Questions, answers and events from the last tick arrive.
3. Sequences whose `wait` is over go on.
4. `on when` and `on every` are checked and run.
5. `out` values are calculated.
6. Operations on the world, such as sounds, weather and new things, are carried out.

Within each step, things take their turn by their identity number, which every thing gets when it is created and which is saved. No result depends on which file or pack was loaded first.

**Regular work** has its own reaction:

```text
on every tick { self.speed_filter.add(self.speed) }
on every 0.5 s { self.display.refresh() }
```

`tick.length` is the duration of a step. Whoever adds something up uses it: `self.distance = self.distance + self.speed * tick.length`. A script that counts ticks would run differently on another step rate; the compiler gives a hint when an `on every tick` changes a state without using `tick.length`.

## 3.3 Own parts and foreign things

| | Own parts, for example `self.door_2` | Foreign things, behind a `Ref` |
| :--- | :--- | :--- |
| Read | yes, the present value | yes, the value from the end of the last tick |
| Call functions that only read | yes | yes |
| Call `mut fn` and sequences | yes, at once | no (`A310`): ask a question, or listen to an event |
| Pass on | lend it as a parameter | only as a `Ref` (`A311`) |

A name from `is some(stop)` stands for the foreign thing until the next wait, with the same limits.

So a thing can be sure that nobody else changes it in the middle of its own work, and the order of things in a tick cannot change what they see of each other. Two buses that look at each other see the same moment.

## 3.4 Permissions

A function that reaches the world says so with `uses`:

```text
public fn start_storm(strength: 0..1) uses weather.write { ... }
```

- As with `fails`, it must be written for traits and `public` functions (`A320`). Elsewhere the compiler works it out, through all calls.
- What the scripts use must be in the pack file (`A321`). What stands there without need gives a hint.
- A trait limits what its implementations may use (`A322`). A door that is installed as a `Door` can therefore never change the weather.
- The game shows the permissions of a pack before it is used for the first time, in plain words.

| Permission | Allows |
| :--- | :--- |
| `sound.play`, `display.draw`, `light.set` | output on the own thing |
| `input.read` | keys and switches that the player uses on the own thing |
| `world.read` | finding and reading foreign things |
| `world.spawn` | creating and removing things |
| `traffic.control` | signals, right of way, closed roads |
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
- `claim.is_winning()` tells whether it counts at present.
- The player and the map have fixed priorities: map 10, scripts 20 to 80, player 100. Other numbers are an error (`A330`).

## 3.6 The `build` phase

A `build fn` creates something that is stored: terrain, planting, placed objects.

```text
build fn embankment(line: Path, height: m) uses terrain.write {
    terrain.raise(line, height: height, slope: 1 / 1.5)
}
```

- It may be called only from `build` code (`A340`), and may not wait, ask or use state (`A341`).
- The result depends only on the parameters, the files of the pack and the seed. The same input gives the same terrain, bit for bit.
- It is calculated again only when one of these has changed.

## 3.7 Limits

| Limit | Counted | When exceeded |
| :--- | :--- | :--- |
| Instructions | per thing and tick | fault |
| Depth of calls | 64 | fault |
| Characters in a text, elements in a list | per value | fault |
| Memory of all states | per thing | fault |
| New things, events, questions | per thing and tick | the rest waits for the next tick, in order |
| Running sequences | per thing | fault |

- Counting goes by instructions, never by time. A slow computer gives the same results as a fast one, only fewer pictures.
- `build` has its own, much larger budget.
- The numbers are **not fixed yet**. They come from measurements in proof 1. `anima profile` shows how much a thing uses.
- What a fault does is described in part 4, section 4.3.

## 3.8 Saving

Scripts do not save anything themselves. OPTS can save between any two ticks and continue exactly there. Between ticks there is no half-finished turn (part 4, section 4.1), and nothing lent is kept over a wait (part 1, section 1.11). So a waiting sequence consists of its place, its values, its `Ref`s and the things it owns.

| Saved | Not saved |
| :--- | :--- |
| `state` | `out`, because it is calculated |
| the identity number of each thing | |
| running sequences and `Async`: place, variables, remaining time | the program |
| open questions, answers and events that have not arrived | usual values from the struct |
| changed definitions and options of `new mut` things | |
| the position of each random generator | |
| claims, with their age | |

- A `Ref` is saved as the full name. If the thing no longer exists after loading, the `Ref` is empty.
- Numbers are written so that reading them gives exactly the same bits.
- The data forms one section of the session save ([ADR-0011](../adr/0011-session-save-format.md)) with its own version.

**When the script has changed since the save**, OPTS keeps what still fits:

| Change | Effect |
| :--- | :--- |
| new field | its start value |
| removed field | dropped |
| renamed field | kept when it says so: `state light: Light = Off formerly lamp` |
| other type | start value, with a message |
| a sequence whose text has changed | cancelled, `at end` runs; an `on phase` begins again from the top |
| a part that no longer exists | dropped, with a message |

The same rules apply when a file is saved in the editor while the game runs. The change happens between two ticks. If the new text has errors, the old program goes on.

*Two things in OPTS do not fit this yet:* the session save writes decimal numbers with the precision of `f32`, and AI traffic is not saved but created anew (ADR-0011, "Consequences"). The first must change for Anima states. Until the second changes, the scripts of AI vehicles start from the beginning after loading.

## 3.9 Chance and repeatability

- `random.chance(30 %)`, `random.between(1 s, 4 s)` and `random.pick(list)` draw from the generator of the thing. Its seed comes from the seed of the drive and the full name of the thing.
- Each thing has its own generator. One more car does not change what the others do.
- The same start, the same inputs and the same version give the same drive. Whether whole drives can be recorded and played back is decided in [decision 0071](../../decisions/0071-replay-format.md), which is still open; Anima fulfils what it needs from scripts.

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
- Reading gives the value from the beginning of the tick. Operations take effect at its end (3.2).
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
    expect bus.door_2.right_leaf.position > 0
    expect bus.door_2.left_leaf.position.near(0, margin: 0.001)

    try opening.request()
    expect bus.door_2.is_open()
}

test "a blocked door reports it" {
    let door = new SwingDoor {}
    world.provoke(door.open, error: DoorBlocked { by: "passenger" })
    expect door.open() fails DoorBlocked
}
```

- A test is a sequence with a small world of its own. It has no picture and no sound, and time runs as fast as the computer allows.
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
element    += host | test
signature  += uses?                                    // behind "fails"
uses        = "uses" name "." name ("," name "." name)*
fn         += "build" signature block                  // instead of "mut"
field      += "state" name ":" type "=" expression "formerly" name
on         += "on" "every" ("tick" | expression) block

host        = "host" "module" path since
            | "host" "mut"? signature since? deprecated?
since       = "since" version
deprecated  = "deprecated" text

test        = "test" text block
statement  += "expect" expression ("fails" path)?
```

## 3.14 Open

| # | Question | Tendency |
| :--- | :--- | :--- |
| O1 | The numbers of all limits | measure in proof 1 |
| O2 | What happens to terrain that somebody changed by hand after a `build fn`? | the change by hand is its own layer on top and stays |
| O3 | Must the player agree to permissions, or only be told? | told, except for `world.spawn` and `traffic.control` in packs that belong to one vehicle |
| O4 | Is one tick of delay for foreign things noticeable, for example when coupling vehicles? | coupled vehicles become parts of one train and then see each other at once |
| O5 | Larger changes between versions than `formerly` can express | a `migrate` block, when the first pack needs it |
