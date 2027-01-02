# Anima 2: Instances

Part 2 of the [language specification](README.md). Draft, edition `2027`. It builds on [part 1](01-types-and-objects.md).

---

## 2.1 From the general to the specific

What appears in OPTS is always one thing, put together in this order. A later layer wins over an earlier one.

| # | Layer | Says |
| :--- | :--- | :--- |
| 1 | `struct` | what such a thing is |
| 2 | `impl` | how such a thing behaves |
| 3 | `variant` | which version of the type it is |
| 4 | `module` of the type | how the equipment follows the options |
| 5 | `module` of the fleet, then the `fleet` itself | what a group of equal things has in common |
| 6 | `module` of the instance, then the `instance` itself | what is special about this one |

- Two changes of the **same layer** to the same path are an error that names both places (`A201`). The order of files or packs never decides.
- Options are settled first, in the order struct, variant, fleet, instance, repaint, player. Then the modules run. The module of a type therefore sees what the instance has chosen, although it stands above it in the table.
- `anima explain "1520" door_2.open_time` prints every layer that touched a value, with file and line.
- A save made with an older struct continues as [part 3, section 3.8](03-world.md) says: what still fits is kept, the rest starts from its start value. **Decided 2026-12-31** (section 2.12, O4).

## 2.2 Variants

```text
variant Musterbus_18_4T of Musterbus_18 {
    mass: 17400 kg
    body: new Mesh { file: "body_4_doors.glb" }
    add door_4: Door = new SwingDoor {}
}
```

- A variant takes the whole type and changes values and parts. It has no behaviour of its own.
- `add` gives it another part. Only a variant can do this, because a part needs a place in the type (`A202`).
- A variant of a variant is allowed, up to four levels (`A203`).
- A `Musterbus_18_4T` can be used wherever a `Musterbus_18` is wanted.

## 2.3 Instances

```text
instance "1520" = new Musterbus_18 {
    mass: 17250 kg                                             // set
    driver_door: new OutwardSlidingDoor { open_time: 1.8 s }   // install
    door_2.left_leaf.move_to: delayed by 0.3 s                 // wrap
}
```

The full name of an instance is its module and its text: `dvg.fleet_1500."1520"`. In its own module, `"1520"` is enough. The same name twice in one module is an error (`A204`).

**Paths.** The left side of every line is a path from the thing to a part, a field or a function: `door_2.left_leaf.move_to`. Parts of a list are counted from 1: `seats[12].fabric`.

- A path that does not exist is an error with the nearest known name (`A205`).
- **State** cannot be set by a path, not even on a `new mut` instance (`A206`). The start value belongs to the struct. The definitions and options of a `new` instance cannot be set after loading (`A206`); a `new mut` instance may change them at the next tick (section 2.5).
- A path may lead into a part that this instance has installed itself.
- The new part must have the trait of the slot (`A207`). If an earlier layer has adjusted the old part, installing another one is an error (`A214`), so that nothing is dropped silently. `replace driver_door: new OutwardSlidingDoor {}` says that this is intended; `anima explain` shows what was dropped.

**Wraps** add something to a function or an `out` and keep the default:

| Wrap | On | Effect |
| :--- | :--- | :--- |
| `delayed by 0.3 s` | sequences, `out` | begins later; for an `out`, follows later |
| `scaled by 1.2` | `out` | multiplies |
| `limited to 0..0.9` | `out` | holds the value within the range |
| `noisy by 2 %` | `out` | adds a disturbance from the seed of the instance |
| `failing with StuckLeaf in 1 %` | functions with this error in `fails` | reports the error now and then, from the seed |

- Several wraps stand behind each other and work from left to right: `delayed by 0.3 s, limited to 0..0.9`.
- A wrap that does not fit the function is an error (`A208`).
- The part itself sees the wrapped value too, when it reads `self.position`; only the `out` expression works with the original.
- Wraps of different layers add up. The outer layer works on the result of the inner one.

**Own behaviour** is an `impl` for a path of the instance:

```text
impl mut Door for "1520".door_3 {
    sequence open() {
        wait 1 s                      // this door hesitates
        try default.open()
    }
}
```

- Here an `impl` does not have to be complete. Everything that is not written stays connected to the type. The rule of part 1 that an `impl` for a trait supplies every `out` and function (`A180`) applies to the `impl` of a type; an `impl` for an instance path is completed by the type's `impl`.
- `default.` calls the next more general layer, including its wraps. Outside such an `impl` it does not exist (`A209`).
- It may not add errors, and it may not add state or fields (`A210`). Whoever needs these writes a struct and installs it.
- `self` is the part. It sees the fields of the part that is really installed there.

**`new` and `new mut`** work as in part 1. `new mut` needs an `impl mut` for the type (`A211`). The parts of an instance are as changeable as the instance itself.

**An instance may be created from another one:** `instance "1522" = new "1520" { mass: 17300 kg }`. It takes over everything, including behaviour, and continues to follow its model. Circles are an error (`A212`).

## 2.4 Fleets

```text
fleet dvg_1500 of Musterbus_18 {
    cars "1500".."1579"
    driver_door: new OutwardSlidingDoor {}
    condition: Worn
}
```

- A fleet supplies the common layer and creates an instance for each number. An `instance` with one of these numbers adds to it and does not repeat it: `instance "1520" in dvg_1500 { ... }`.
- A thing belongs to at most one fleet (`A213`).
- All cars of a fleet share one compiled program (ADR-0061, A8). Only the differences are stored for each car.
- `cars` accepts ranges and lists. Leading zeros and letters stay as they are written: `"A01".."A20"`.

## 2.5 Options

An option is a choice that is made when the thing is loaded.

```text
struct Musterbus_18 {
    /// Air conditioning on the roof.
    option roof_climate: bool = false
    /// Destination display.
    option display: DisplayKind = Led

    roof_unit: Optional<ClimateUnit> = none
}
```

| Kind | Type | In our census of OMSI set variables |
| :--- | :--- | :--- |
| Switch | `bool` | about 500 of 782 names |
| Choice | an `enum` | about 150 names count from 0 or 1, 44 more have gaps |
| Number or text | with a range, such as `int(1..9999)` | vehicle numbers, registration plates |

*Source of the numbers: [setvars](../formats/text/vehicles/setvars.md), section 3 (census of 2026-10-18). A vehicle there has 36 options in the median and at most 83. Counted names lose their meaning in OMSI; an `enum` keeps it.*

- An option stands in the struct, so that every car of the type and every repaint can use it. An instance or a fleet may declare further ones for itself.
- An option has a type and a usual value (`A220`). Its `///` text is the label in the game menu.
- Options are set like fields: `roof_climate: true`. An unknown one is an error (`A221`).
- Options cannot be changed while driving, except on a `new mut` instance. There the modules run again, and the result appears at the next tick. Only parts whose result is different are exchanged. The new part starts fresh, the sequences of the old one are cancelled, and a `Ref` to it is empty.
- An option that no module and no function reads is reported as a hint.

## 2.6 Modules

A `module` turns options into equipment.

```text
module roof_climate of Musterbus_18 {
    switch roof_climate {
        true  => install roof_unit = new RoofClimateUnit { cooling: 32 kW } at roof_front
        false => omit roof_unit
    }
}
```

| Command | Effect |
| :--- | :--- |
| `install path = new ... at place` | puts a part into the slot; `at` may be left out if the slot has a place |
| `omit path` | the part is not loaded: no weight, no power, no sound. The slot must be `Optional` (`A230`) |
| `hide path` | the part is there and works, but is not drawn |
| `path: value` | sets a value, as in an instance |

- `of` names a type, a fleet or an instance. The module of a type also works for cars without a name, such as those of the AI traffic: OMSI lists these cars in `ailists.cfg`, and a `.zug` file can be one of them ([zug](../formats/text/zug.md)). If a fleet or an instance has a module of the same name, that one **replaces** the more general one.
- Inside are only these commands, `if`, `switch` and `for`, with commands in their blocks. Any other statement is an error (`A004`). A module reads options and definitions, never state (`A231`), because it runs before the thing exists.
- A module must treat every case of an option (`A152` of part 1).
- A module must not read a path that a module changes (`A234`); otherwise the order of the modules would matter.
- Two modules of one layer must not change the same path in the same case (`A201`). The compiler checks every combination of the options that both use; above 1,024 combinations the check happens while loading.
- What a module installs, the instance can still adjust: the instance is the later layer. If the options leave the part out, its adjustments rest and are not an error; a place is the exception (`A244`, section 2.7).
- Two modules of the same thing must not have the same name (`A232`). A module of the same name on a fleet or an instance replaces the one on the type (above); `A232` applies only to two modules of the same name on the same thing.

## 2.7 Places

```text
struct Musterbus_18 {
    body: Mesh = new Mesh { file: "body.glb" }
    roof_front: Point = body.point("roof_front")
    roof_rear:  Point = body.at(forward: -4.20 m, up: 3.05 m)
}

instance "1520" = new Musterbus_18 {
    roof_unit at roof_front { forward: 0.40 m, up: 0.02 m, turn: 180 deg }
}
```

- A `Point` has a parent, three distances and three angles. `forward`, `right`, `up` are distances in the directions of the parent; `turn`, `pitch`, `roll` are angles around up, right and forward. What is left out is zero.
- A positive `turn` turns to the right, a positive `pitch` raises the front, a positive `roll` lowers the right side. They are applied in this order: `turn`, `pitch`, `roll`.
- `at` names the point and shifts the part from there. A place from a later layer **replaces** an earlier one; it does not add to it.
- A place for a slot that holds no part, for example `roof_unit at roof_front` while `roof_climate` is false, is an error (`A244`).
- `body.point("...")` is checked when the pack is built. A name that is missing in the model is an error (`A240`).
- Without `at`, a part sits at the origin of its parent.
- A part moves with its parent and brings its mass. The centre of gravity is calculated again.
- Checks that give warnings: floating (`A241`), inside another part (`A242`), outside the permitted outline (`A243`).
- **Size cannot be changed** by a script: size is not a path, so `door.size: 1.1` is an error for a missing path (`A205`). A scaled door would have the wrong mass and the wrong sound; it is another part.

## 2.8 The default instance

```text
default instance "demo" = new Musterbus_18 { paint: "white" }
```

| Asked for | Loaded |
| :--- | :--- |
| an instance, by a repaint, a map or a timetable | this instance |
| a type | its default instance |
| a type without a default instance | struct and `impl` alone, with the usual values |
| an instance that is missing | as for its type, with a message in the log and in the editor |

- A type has at most one default instance, and only the pack of the type may name it (`A250`).
- A variant without a default instance uses its own usual values, not the default instance of its type.
- The same holds for everything that can be placed: vehicles, people, animals, objects and sound emitters.

**Several cars from one description.** A map may place "a Musterbus_18" twenty times; OMSI maps name their AI vehicles in `ailists.cfg` ([zug](../formats/text/zug.md)). Each one becomes a thing with its own state and its own seed. A named instance exists **once in the world**: asking for `"1520"` a second time gives a message, and the type is loaded instead. This also holds for a timetable that needs the same named car twice at the same time: the timetable is wrong then, and the message says so. **Decided 2026-12-31** (section 2.12, O2). The timetable side is OMSI's own: a vehicle follows one run of a timetable ([timetable](../formats/text/timetable.md)).

## 2.9 Repaints

```text
repaint "City Lights 1520" of "1520" {
    textures: "paint/city_lights"
    roof_climate: true
}
```

- `of` names an instance, a fleet or a type.
- A repaint sets textures and options, and nothing else (`A260`). A painter can therefore not break a vehicle.
- If the instance is missing in a later version of the vehicle, the repaint is shown under the type, with a message.
- A repaint carries no sounds and no destination font. A font is an option of the type (section 2.5), and sounds belong to the thing. **Decided 2026-12-31** (section 2.12, O1).
- The OMSI side is the repaint system: presets name repaints, and `[setvar]` variables switch equipment ([repaints](../formats/text/repaints.md)).

## 2.10 Condition and seed

Every struct that can be placed has the option `condition: Condition = Good`, with the cases `New`, `Good`, `Worn` and `Neglected`. `condition: Worn` asks the library for typical quirks, such as slower doors. They are ordinary wraps, and `anima explain` shows them. The need is a design goal of [ADR-0061](../adr/0061-anima-language.md) (section 6, "generated quirks"), not a behaviour taken from OMSI.

- The seed comes from the full name of the instance alone, not from the drive. The same car has the same quirks in every run and on every computer.
- Cars without a name get their seed from the map or timetable entry that creates them.
- Quirks never overwrite what the instance says itself.

## 2.11 Grammar of this part

The notation and the missing names are those of [part 1](01-types-and-objects.md).

```text
element    += variant | instance | fleet | module | repaint

variant     = "variant" TypeName "of" path "{" items(change | added | connect) "}"          // connect: part 4, section 4.10
added       = "add" name ":" type ("=" expression)?
instance    = "default"? "instance" text "=" "new" "mut"? source "{" items(change | option | connect) "}"
            | "instance" text "in" path "{" items(change | option | connect) "}"
source      = path | thing
fleet       = "fleet" name "of" path "{" "cars" cars end items(change | option) "}"
cars        = text (".." text)? ("," text (".." text)?)*
option      = "option" name ":" type "=" expression
module      = "module" name "of" (thing | path) "{" (command end)* "}"
command     = "install" way "=" new place? | "omit" way | "hide" way | change | connect
            | cif | cswitch | cfor
cblock      = "{" (command end)* "}"                 // the blocks of a command hold commands only
cif         = "if" expression cblock ("else" (cif | cblock))?
cswitch     = "switch" expression "{" items(pattern "=>" (command | cblock)) "}"
cfor        = "for" name "in" expression cblock
literal    += number "%"                             // 30 %: a float of 0.3, as in part 1, section 1.2
repaint     = "repaint" text "of" (thing | path) "{" items(way ":" expression) "}"

change      = "replace"? way ":" (expression | wrap ("," wrap)*) | way place
way         = name ("." name | "[" expression "]")*
place       = "at" way record?
thing       = (path ".")? text
wrap        = "delayed" "by" expression | "scaled" "by" expression
            | "limited" "to" range | "noisy" "by" expression
            | "failing" "with" path "in" expression

impl       += "impl" "mut"? path "for" thing ("." way)? "{" ... "}"
```

## 2.12 Open

| # | Question | Tendency |
| :--- | :--- | :--- |
| O1 | May a repaint also carry sounds or a destination display font? | Decided 2026-12-31: textures and options only; a font is an option (section 2.9) |
| O2 | Is once in the world right for a named car, also in a timetable that needs it twice at the same time? | Decided 2026-12-31: yes; the timetable is wrong then, and the message says so (section 2.8) |
| O3 | Which further wraps are needed? | Decided 2027-01-02: further wraps wait for the first real vehicle that needs one ([decision 0097](../../decisions/0097-owner-decisions-2027-01-02-anima-editor-and-assets.md)) |
| O4 | How does a car with a new version of its struct continue from an old save? | Decided 2026-12-31: as part 3, section 3.8 says: what still fits is kept, the rest starts from its start value, with a message (section 2.1) |
