# Anima: open design gaps (research, 2026-12-31)

Scope: the design questions that the specification of [part 1](../../src/anima/01-types-and-objects.md) to [part 4](../../src/anima/04-time-and-rules.md) and [ADR-0061](../../src/adr/0061-anima-language.md) leave open or answer inconsistently. This is a research report for the owner to decide. It does not review the spec for contradictions in general; another agent does that. No code was changed and nothing was built.

Two kinds of evidence are used below:

- **Verified** means I read the file in this worktree (line numbers are from the files on branch `agent/res-anima-gaps`).
- **Second hand** means a web search result (title and snippet only; I did not open the pages with WebFetch). Those are marked where used.

## Summary table

| # | Question | Verdict | Next step |
| :-- | :--- | :--- | :--- |
| 1 | Placing a part into an empty `Optional` slot | Gap: the spec has two spellings for install and no place on a slot | Owner picks P2 (place on the slot); grammar change in part 2 |
| 2 | Syntax for coupling vehicles into a train | Real conflict: part 3 says "parts of one train", ADR section 9 says "handshake" | Owner picks the model; then a headless test (proof 1 style) |
| 3 | What "a pack that belongs to one vehicle" means | Undefined (part 3 says so itself) | Owner picks P1 (declared key, compiler-checked); add error code |
| 4 | `fail ... by: passenger` and `driver.show(e)` | Both are wrong by the spec's own rules; types are undeclared in examples | Fix examples: `by: Ref<Passenger>`, `e.text()`; declare types via `opts` |
| 5 | Missing error codes | Four real gaps (literal index 0, enum pattern arity, trait demand, `terrain.write` outside `build`); also no general type-mismatch code | Assign free codes (listed in section 5); owner accepts |
| 6 | Units that weather and heating need | Weather: at least 6 units missing from the table; heating: evidence too thin | Read the owner's `.owt` and heating notes once more; decide the rows when a first use exists |
| 7 | Fuel as a connection medium | Open; no evidence in the docs that any feature needs a fuel network | Do not add now; first answer "is fuel flow a feature need?" |

---

## 1. Placing a part into an empty slot

**Question and location.** How is a part put into a slot that is `none` (for example `roof_unit` in [02-instances.md](../../src/anima/02-instances.md) line 120 of the struct example, `roof_unit: Optional<ClimateUnit> = none`)? The spec offers three spellings, and they do not agree:

- Instance: `driver_door: new OutwardSlidingDoor { ... }` is called "install" (02-instances.md:45).
- Module: `install roof_unit = new RoofClimateUnit {...} at roof_front` (02-instances.md:153 in the table, 02-instances.md:161 in the ADR module).
- Place: `roof_unit at roof_front { forward: 0.40 m, ... }` (02-instances.md:176), which only moves a part.

Table 2.6 says "`at` may be left out if the slot has a place" (02-instances.md:153). But the grammar for a struct field (01-types-and-objects.md:388, `field = "state"? name ":" type ("=" expression)?`) has no place. So nothing in the spec says where a slot gets its place. **Verified.**

**Answer.** The spec does not say what `roof_unit at roof_front {...}` means when `roof_unit` is `none`. Part 2 states that a path must exist (A205), but an empty slot still exists as a path. The conflict is between "install with a place" and "move a place". **Likely**, from reading; it is not tested.

**Proposals.**

- **P1: `install` in instances too.** `install roof_unit = new RoofClimateUnit {} at roof_front` also in an instance. Rule: `install` fills an empty slot, and `replace` (already in 02-instances.md:57, A214 context) replaces a filled one. Pro: one verb everywhere. Con: the spec then has three ways to install (`name: new`, `install`, `replace`), which breaks the rule of ADR section 9 "one way for each thing".
- **P2: the slot carries its place (recommended).** The field may name a place: `roof_unit: Optional<ClimateUnit> = none at roof_front`. A later `install` or `name: new` needs no `at`; an `at` in an instance moves the part from the slot's place. A place on an empty slot with no install is an error (new code A244, free). Pro: the struct says where the part goes, which matches ADR section 8 ("the struct gives the usual place"). Con: one grammar change in part 1 section 1.8 and part 2 section 2.7.
- **P3: fill-only with `new`.** Only `name: new X {}` fills a slot, and `install` and `replace` are removed. Pro: the smallest language. Con: no place for a part that a module adds (the module needs `at` for the place).

**Example (P2).**

```text
struct Musterbus_18 {
    roof_front: Point = body.point("roof_front")
    roof_unit: Optional<ClimateUnit> = none at roof_front   // the slot's usual place
}

module RoofClimate of Musterbus_18 {
    switch roof_climate {
        true  => install roof_unit = new RoofClimateUnit { cooling: 32 kW }   // no `at` needed
        false => omit roof_unit
    }
}

instance "1520" = new Musterbus_18 {
    roof_unit at roof_front { forward: 0.40 m, up: 0.02 m }   // moves, does not fill
}
```

**Next step.** Owner decides P2. Then add conformance examples for A244 and for `install` on a filled slot (A214). No code is needed for the decision.

**Novel solutions.** See section 8, item N1.

---

## 2. Syntax for coupling vehicles into a train

**Question and location.**

- Part 3 says: "Coupled vehicles become parts of one train, and then see each other at once, without the one-tick delay of foreign things" (03-world.md:76, and the answer at 03-world.md:320, O4).
- ADR-0061 says: "Driver and door release, bus and traffic light, **two coupling vehicles**, passenger and ticket printer: all are handshakes" (ADR line 352).
- Part 4 `connect` is only for media Air, Current and Heat (04-time-and-rules.md:351-384, medium table at 370-374); data is "no medium" (04-time-and-rules.md:378).
- Part 1 ownership: every thing has one owner (01-types-and-objects.md:357), and a part can be given away only if its field is `Optional` (01-types-and-objects.md:375, A196). A train that owns its cars therefore has no rule that allows it.

**Answer.** The spec contains two incompatible models: coupling is either a handshake (ADR) or a shared owner built by the engine (part 3). Neither gives a syntax for the coupling itself. **Verified** (conflict); the syntax is **open**.

Facts from the repository that bear on the choice (**verified**):

- A `.zug` file lists the cars of a consist front to back, with orientation 0 or 1 (zug.md:41), and each car has coupling points `[coupling_front]` and `[coupling_back]` (zug.md:58). So the data has geometric coupling points, not a medium.
- The `[couple_front]` item is closed for buses with no data (see [iss075-2026-12-24.md](iss075-2026-12-24.md)). Runtime coupling is therefore not needed by existing OMSI data; the consist is fixed by the file.

**Proposals.**

- **P1: coupling is a handshake.** `ask rear.couple(with: Ref(front)) within 3 s { ok => ... error(Timeout) => ... }`. The other side answers `accept into` the train. Pro: matches the ADR, refusal is possible (speed, distance). Con: needs a train owner that does not yet exist in the spec, and "see at once" needs that owner anyway.
- **P2: coupling is a connection of a coupler medium (recommended for consists).** `connect bus_1.coupling_back -> bus_2.coupling_front` with a new medium `Coupler`. The engine creates a `Train` owner for each connected group, and the cars of a group see each other at once because they have one owner. Pro: reuses part 4's `connect`, maps directly to `[coupling_front]` and `[coupling_back]`. Con: it adds a fourth medium that is mechanical, and a connection solver in fixed steps (04-time-and-rules.md:383) would not give "at once". So the owner, not the solver, must carry the effect.
- **P3: explicit `train` struct from the consist file, built in `build`.** `build train "M-Train" { cars: [...] }`. The train owns the cars; coupling at runtime is out of scope. Pro: no runtime ownership change. Con: no runtime uncoupling, and the `build` phase cannot take cars that a tick sequence owns.

**Recommendation.** P2 for the consist as fixed by the `.zug` file, plus P1 for the runtime decision to couple (the coupling action is a handshake that ends with `accept into` the new `Train`). This keeps both the ADR (handshake) and part 3 ("see at once") true.

**Example.**

```text
struct Train {                                  // owner created by the engine per connected group
    state cars: List<Musterbus_18> = []
}

// on connection: the engine forms the Train and gives each car to it (rule of part 3, section 3.3)

impl mut Musterbus_18 {
    sequence couple_to(other: Ref<Musterbus_18>) fails Gone, BusyCoupler {
        ask other.accept_coupling(with: Ref(self)) within 3 s {
            ok              => self.coupling_back = connected
            error(Timeout)  => self.report(CouplingSilent)
        }
    }
}
```

**Next step.** Owner chooses the model. Then a headless test in the style of ADR proof 1: two cars, coupling, one owner afterwards, both see the same speed in the same tick. Check first whether the ownership rule allows a `List` of things to be given to a `Train` (01-types-and-objects.md:370-375); the spec says `give` is only for `Optional` fields, so a `List` form needs a decision.

**Novel solutions.** See section 8, item N2.

---

## 3. What "a pack that belongs to one vehicle" means

**Question and location.** Part 3 says `world.spawn` and `traffic.control` need the player's agreement "in packs that belong to one vehicle", and that "whether a pack 'belongs to one vehicle' is not yet defined in the pack file" (03-world.md:95). The `pack.toml` example has no such key (03-world.md:11-19). **Verified.**

**Answer.** Undefined. The term has no definition and no error code. **Verified.**

**Proposals.**

- **P1: a declared key, checked by the compiler (recommended).** `owner = "Musterbus_18"` in `[anima]`. The compiler checks that every `of`, `impl ... for`, `repaint of`, `variant of` and `module of` in the pack names that type, its variants, its fleets or its instances (new code A304, free). A pack without the key may not have `world.spawn` or `traffic.control` in a vehicle sense; the player then must agree to nothing. Pro: explicit, visible in the game dialog, checked. Con: the author must write the key.
- **P2: derived, not declared.** The compiler computes the owner: a pack "belongs" to a vehicle when all its targets resolve to one type tree. Pro: nothing to declare. Con: a pack that adds one repaint for a second type silently changes the dialog.
- **P3: scope in the permission.** `uses world.spawn(of: Musterbus_18)`, so the permission names what it may spawn or control. Pro: the finest grain, and the dialog can show it. Con: changes the grammar of `uses` (03-world.md:294) and makes the permission table in section 3.4 larger.

**Recommendation.** P1 with the check. P3 is a later refinement, and it is compatible with P1.

**Example (P1).**

```toml
[anima]
edition = "2027"
opts    = "1.4"
owner   = "Musterbus_18"        # this pack belongs to one vehicle type
uses    = ["sound.play", "world.spawn"]
```

A `world.spawn` in such a pack is allowed, and the player agrees to it (03-world.md:95). A `repaint of "1520"` is fine; a `traffic.control` line in the same pack is an error (A304) because it reaches past the vehicle.

**Next step.** Owner decides. Add the key to part 3, section 3.1, and the code A304 to the error table.

**Novel solutions.** See section 8, item N3.

---

## 4. `fail ... by: passenger` and `driver.show(e)`

**Question and location.**

- ADR line 316: `fail DoorBlocked { by: passenger }`. The error is declared as `error DoorBlocked { by: text }` (01-types-and-objects.md:229). The name `passenger` is not declared in the example, and a thing is not a `text`. **Verified.**
- ADR line 311: `error(e) => driver.show(e)`. `driver` is not declared; `e` is an error value. Part 4 gives every error `.text()` for people (04-time-and-rules.md:149). Part 4 also uses `self.driver.show("Door 2: {b.by}")` with text (04-time-and-rules.md:141). **Verified.**
- Undeclared names in the spec examples (rough scan of all ```text blocks in parts 1-4 and ADR 0061; names used in capital case and never declared): `Approach`, `Bus`, `ClimateUnit`, `Compressor`, `Decision`, `Display`, `DisplayKind`, `Junction`, `Logo`, `FareTable`, `SelfTest`, `Ticket`, `TrafficLight`, `Vehicle`, `OutwardSlidingDoor`, `RoofClimateUnit`, `Pipe`, `Terrain`, `Claim`. Lower-case names such as `driver`, `passenger`, `printer` are also undeclared in the examples. **Verified** (scan, rough).

**Answer.** Both lines break the spec's own rules: `by: text` takes no thing, and `driver.show(e)` passes an error where a display takes text or a screen. A type mismatch has **no general error code** in the spec. A112 (int and float), A113 (money), A120 (units) and A150 (bool) are specific; nothing says "wrong type for field or argument". **Verified** (grep of codes).

**Proposals.**

- **P1: fix the examples only.** `fail DoorBlocked { by: Ref(passenger) }` with `by: Ref<Passenger>` in the error, and `driver.show(e.text())`. Declare the types in the examples or say they come from `opts` (ADR section 11 names `opts.display`). Pro: no grammar change. Con: the undeclared names remain unless each example declares them.
- **P2: examples are conformance code.** Part 1 section 1.14 already says the examples become conformance tests, but no rule says they must compile against a declared `opts` interface (03-world.md:221-232 shows `host` declarations). Pro: catches this class of error at once. Con: every example needs its stubs.
- **P3: a general mismatch code.** Add A153 (free) "a value does not have the type that the field, parameter or error record needs", plus A165 (free) "a name that nothing declares", with the nearest known name as suggestion, as A163 and A205 do.

**Recommendation.** P1 now (the two lines are simply wrong), P3 as codes (they are missing in the spec), and P2 when the first conformance test is written.

**Example (fixed).**

```text
error DoorBlocked { by: Ref<Passenger> }

sequence open_door() fails DoorBlocked {
    let passenger = self.seat_check()           // a foreign thing, read by reference
    fail DoorBlocked { by: Ref(passenger) }
}

ask self.door_2.open() {
    ok                 => self.lamp.off()
    error(e)           => self.driver.show(e.text())
}
```

**Next step.** Owner accepts; edit the two ADR lines and the examples in the same change (the ADR and the spec must agree, as CLAUDE.md section 10 requires for spec-level docs). Not done by this agent (research only).

**Novel solutions.** See section 8, item N4.

---

## 5. Missing error codes

The codes used in the spec (grep over parts 1-4 and the ADR) are a set of numbers in A001-A470. Numbers not used anywhere in the spec include A103, A105-A109, A118-A119, A153, A155-A159, A165-A169, A171-A179, A244, A342, A304. **Verified.** The four gaps the owner named:

**5a. Literal index 0.** Part 1 says list positions begin at 1 and `speeds[i]` gives an `Optional` for positions outside 1 to the length (01-types-and-objects.md:212). For paths, part 2 says parts are counted from 1 (02-instances.md, section 2.3 "Paths": "Parts of a list are counted from 1: `seats[12].fabric`"), and a missing path is A205. So for a path `seats[0]` A205 may already apply; for an expression `speeds[0]` the text gives `none`, which hides a likely bug.
- P1: A103 (free) "a constant index below 1 is an error" (only for literals; non-constant indices stay `none`). Recommended.
- P2: a constant index is `none` at runtime and a hint (no error). Pro: no new code. Con: a hint is easy to miss.
- P3: the same rule as A205, for both paths and expressions.
Example: `let first = speeds[0]    // error A103`.

**5b. Enum pattern arity.** `Moving(speed)` must bind as many names as the case has values (01-types-and-objects.md:227: "Values in a pattern stand in the order of the declaration"). The spec says nothing when the count differs, and `Blocked` may be written without values (01-types-and-objects.md:227).
- P1: A155 (free) "a pattern binds a different number of values than the case has" (recommended).
- P2: allow fewer names (ignored tail) and error only on more.
- P3: bind by name (`Moving(speed: s)`), with A155 for an unknown name.
Example: `Moving(speed, extra) => ...   // error A155`.

**5c. Trait demand.** `trait PowerDoor: Door + Electric` is "a demand, not inheritance: nothing is passed on" (01-types-and-objects.md:274). The spec does not say where the demand is checked when an `impl PowerDoor for X` lacks `Door` or `Electric`, and no code exists. A180 is about supplying the trait's own items, not demands.
- P1: A171 (free), checked at the `impl` that names the trait. Recommended.
- P2: check at the slot (where a `PowerDoor` is wanted). Pro: earlier for the installer. Con: a struct could be valid in one slot and invalid in another.
- P3: the demanded traits are copied into the `impl` so the author writes them out (no demand at all). Con: loses the ability to ask "is this a PowerDoor?" with a demand.
Example: `impl PowerDoor for SwingDoor { ... }  // error A171: SwingDoor has no Electric`.

**5d. `terrain.write` outside `build`.** Part 3 says terrain is written "only in the `build` phase" (03-world.md:105), and A340 and A341 restrict `build fn` (03-world.md:147-148). Nothing forbids a plain `fn` or a `sequence` that declares `uses terrain.write`, or a tick sequence that calls the host operation directly. The host examples (03-world.md:223-232) carry no phase marker.
- P1: A342 (free) "`terrain.write` only in `build` code", checked at the declaration (recommended).
- P2: a host marker `host fn ... in build` and A340 applied to host operations as well.
- P3: a runtime fault. Con: the spec prefers compile errors.
Example: `sequence raise() uses terrain.write { ... }   // error A342`.

**Recommendation for the set:** A103, A155, A171, A342 as above, plus A153 and A165 from section 4. All are numbers the spec has not used, so no existing meaning changes.

**Next step.** Owner accepts the codes. Each one needs one conformance file in the form of part 1 section 1.14 (the expected error on the named line).

**Novel solutions.** See section 8, item N5.

---

## 6. Units that weather and heating will need

**Question and location.** Part 1 unit table (01-types-and-objects.md:91-112) and the stored list (01-types-and-objects.md:124). The table is closed, and a compound unit that is not in the table "may be used inside a function, but not as the type of a field (A122)" (01-types-and-objects.md:119). So every compound that a field needs must be a row. The owner's O4 says the list is open until weather and heating have real uses (04... 01-types-and-objects.md:473).

**Weather evidence (verified, docs only).** The `.owt` keywords documented in [environment.md](../../src/formats/text/environment.md) (table around lines 44-53):

| Keyword | Documented reading | Unit in the table? |
| :--- | :--- | :--- |
| `[fog]` first value | visibility range in metres | yes, `m` |
| `[fog]` second value | thickness of the fog layer, 0.5 to 1 | `m`? the doc says ratio; no unit |
| `[wind]` | direction in degrees from; speed in m/s | yes, `deg`, `m/s` |
| `[temp]` | temperature and dew point | yes, `degC` |
| `[press]` | pressure in hPa (no consumer yet) | **no**: table has `Pa`, `kPa`, `bar`, not `hPa` |
| `[clouds]` | base height in metres | yes, `m` |
| `[precip]` second value | intensity on a 0 to 255 scale | **no**: an OMSI scale, not a unit; needs `mm/h` or a documented scale |
| `[groundwet]` | wetness parameters, scaled to 0 to 255 and 0 to 120 | no unit; a ratio `0..1` |

**Weather units missing from the table (candidate rows):** `hPa` (pressure); `mm/h` (rain rate; `mm` exists, the compound does not); `cm` snow depth is present; `W/m2` (solar irradiance, for light and the sun); a relative-humidity `0..1` needs no row because `%` is a literal (01-types-and-objects.md:34), not a unit.

**Heating evidence (verified, limited).** The heating script is documented only by variable names (`heizung.osc`: `cabinair_temp`, `fanheater_t_target`; [script-sets.md](../../src/formats/text/vehicles/script-sets.md) line 77). Their units are not documented, so **open**.

**Heating units the spec would need (candidates, not verified against content):** temperature `degC` (present); heat power `W` and `kW` (present); energy `kWh` (present); heat capacity `J/K` (compound, missing); thermal resistance `K/W` (missing); air flow `m3/s` (present) and `m3/h` (cabin ventilation is often given per hour; missing); mass flow `kg/s` (missing); fuel flow `l/h` (`l/min` exists, `l/h` missing); fuel energy `MJ` (missing).

**Answer.** Weather needs about six rows (`hPa`, `mm/h`, `W/m2`, and a documented scale or `0..1` for precipitation intensity). Heating needs at least `J/K`, `K/W`, `kg/s`, `m3/h`, `l/h`, `MJ`, but its units are not yet documented, so this list is a **likely** need, not a proven one.

**Proposals.**

- **P1: add rows when a first use exists (current O4 tendency).** Pro: no guessing. Con: each row is a grammar and quantity change late.
- **P2: add the rows now, for both domains.** Pro: no later change. Con: unused rows are the "feature that only saves characters" that ADR section 9 forbids.
- **P3: a pack-declared quantity with a conversion table.** A pack may define `quantity Intensity = 0..255 scale` with a documented factor to a physical unit. Pro: OMSI-style scales do not need a table change. Con: a new kind of declaration.

**Recommendation.** P1 for the spec, but the weather rows `hPa`, `mm/h`, `W/m2` are needed by `[press]` and `[precip]` as soon as weather is written; so start the weather rows with its first domain step, and leave heating until the heating script's units are read from the docs.

**Next step.** Owner (or a docs pass) documents the units of the `heizung` variables. Then decide the rows. No code.

**Novel solutions.** See section 8, item N6.

---

## 7. Fuel as a connection medium

**Question and location.** Part 4 media: `Air`, `Current`, `Heat` (04-time-and-rules.md:370-374). Coolant is "the next medium" (04-time-and-rules.md:378). Open point O4 names fuel but "the tendency does not name" it (04-time-and-rules.md:434). **Verified.**

**Answer.** Open. The docs do not show any fuel network or fuel-flow feature. The only fuel reference in the docs is the `[petrolstation]` flag on scenery objects ([sco-sli-audit.md](../../src/formats/text/sco-sli-audit.md) line 110), which is a map object, not a vehicle fuel system. **Verified** (absence of evidence in the docs; not a proof that OMSI has no fuel model).

**Proposals.**

- **P1: `Port<Fuel>` like `Port<Air>`.** Pressure in `bar`, flow in `l/min`. Pro: same solver. Con: fuel is also a stored amount, which a connection cannot express; the tank level must be state anyway.
- **P2: a general `Port<Liquid>` with a fluid kind.** Coolant, fuel and oil share pressure and flow; the kind is a value in the port. Pro: one medium for all liquids, which matches the "next medium" of part 4. Con: a kind in the type makes A470 (only ports of the same medium fit) more complex.
- **P3: fuel is not a medium: tank is state, consumption is a question.** `ask tank.take(volume: 2 l) within 1 s { ... }`. Pro: no solver; the engine's fuel use is a handshake. Con: no pressure or flow dynamics, so fuel-pump faults cannot be modelled as physics.

**Recommendation.** Do not add a medium yet. If a feature needs pressure drop or pump behaviour, P2 (liquid with a kind) covers coolant and fuel together; if it only needs a level and a consumption rate, P3 is enough and no medium is needed.

**Next step.** Owner answers the question "does any planned feature need fuel pressure or flow, or only the level?" Then the choice follows.

**Novel solutions.** See section 8, item N7.

---

## 8. Novel solutions

Per the owner's requirement, each idea gives what is new, how it works, what I searched, the nearest prior work, the risk and the smallest experiment. Web search was used in standard mode; I read result titles and snippets, not the full pages. Where a search finds prior work, the idea is not new and is marked so. A search cannot prove that nothing exists; where nothing turned up I write "no prior work found".

**N1. Slot with a typed mount point (for section 1).** New: a slot in a struct carries a declared mount point, and the compiler checks that the part's own mount point exists, so an installed part cannot be attached to a point that the part does not have. How: the slot's `at` names a point of the parent; the part declares `mount: Point` as a field; `install` checks that the two are compatible. Searched: "declarative attachment points slot override scene graph vehicle configuration DSL". Nearest prior work: TresJS attaches children with an explicit `attach` prop ([TresJS child attachments](https://tresjs-docs.netlify.app/essentials/concepts/child-attachments)); typed named slots with compile-time checks in UI composition, found in a design proposal on hackmd ([hackmd](https://hackmd.io/@patrickg/rkfZUqbcZe)). Risk: the parent and part mount points must be kept in step when a part changes. Smallest experiment: write three example vehicles with one slot each and count how many edits a renamed point needs with and without the check.

**N2. Consist as an engine-owned owner, formed by a connection, with a handshake to accept the link (for section 2).** New: the owner of a group of cars is created by a connection event (not by a script), and a physical coupling decision is taken as a handshake whose `accept into` gives the car to the new owner in one step (part 4's ownership rule). How: P2 plus P1 above. Searched: "railway vehicle coupling simulation automatic coupler model train consist data format". Nearest prior work: the Digital Automatic Coupling (DAC) work defines a "consist" as a vehicle unit (one vehicle, several, or a whole train), with a Consist Control Unit and a DAC Control Unit ([OE rolling stocks prepared to DAC, rail-research.europa.eu](https://rail-research.europa.eu/wp-content/uploads/2025/06/OE-rolling-stocks-prepared-to-DAC_V0.2-draft.pdf), second hand, title and snippet only). The 1981 AAR/FRA report separates the vehicle data from a run library that forms the consist ([FRA archive](https://railroads.dot.gov/sites/fra.dot.gov/files/fra_net/16084/1981_INTERACTIVE%20SIMULATION%20AND%20COMPUTER%20GRAPHICS%20FO%281%29.PDF), second hand). So the consist concept is prior art; the ownership-by-handshake in a language is **no prior work found**. Risk: a coupling that is accepted but physically fails; the owner must then decide. Smallest experiment: a headless test with two cars, one handshake, and an assert that both cars have one owner in the next tick.

**N3. Permission bound to a subject (for section 3).** New in this context: the permission names the object type it may touch (`world.spawn(of: Musterbus_18)`), so the player's dialog can say exactly what a pack reaches. How: P3. Searched: "capability-based permissions scoped to a specific object rather than global permission". Nearest prior work: object-capability systems, where access is a reference to one object and attenuation wraps it ([Koepke, arXiv 1907.07154](https://arxiv.org/pdf/1907.07154); [Object-capability model, Wikipedia](https://Www.Wikipedia.org/wiki/Object-capability_model)). The concept is prior art. Applying it to a game content pack's declared permissions with a player-facing dialog: **no prior work found**. Risk: the scope syntax grows; every `uses` line gets a parameter. Smallest experiment: take three sample packs and check whether a dialog with scoped permissions names the same things a human would.

**N4. Examples as compile-checked conformance code against the `opts` stubs (for section 4).** Not new. Rust documentation tests do this (they compile examples in the docs). Searched: not needed; this is known practice. I list it only because the spec's own examples are the weak point here. Risk: low. Experiment: compile every example of part 4 against stubs and count the failures.

**N5. Error codes with a runnable explanation (for section 5).** Not new: rustc's `E`-codes with an explanation page are long established. Nothing in the spec says codes get an explanation with a failing example; part 1 section 1.14 already gives the conformance format, so the link between an `A`-code and its example is the existing mechanism. I list it as a suggestion only; **no novelty claimed**.

**N6. Pack-declared unit rows (for section 6).** New in Anima's setting: a pack declares a scale (for example OMSI's 0 to 255 precipitation intensity) with a documented factor, so the core unit table stays closed. How: P3. Searched: "F# units of measure type checking dimensional analysis language" ([F# units of measure, Microsoft Learn](https://msdn.microsoft.com/library/dd233243(v=vs.100)); [F# spec](https://fsharp.github.io/fslang-spec/units-of-measure)). Nearest prior work: F# lets a program declare its own `[<Measure>]` units, checked at compile time and erased at run time. So user-declared units are prior art; a pack-scoped *scale with a conversion factor* in a content language: **no prior work found**. Risk: two packs with incompatible scales. Smallest experiment: encode the 0 to 255 intensity as a scale and check that two packs cannot add two scales.

**N7. Fuel as a handshake consumption rather than a medium (for section 7).** Not new as a concept: physics engines and simulators model consumption as a state change. The idea of making the consumption itself a checked handshake with a timeout (P3) is an application of part 4's rules. Nearest prior work: Modelica's `FluidPort` carries pressure and mass flow for a parameterised medium ([Modelica.Fluid interfaces, Wolfram mirror](https://reference.wolfram.com/system-modeler/libraries/Modelica/Modelica.Fluid.Interfaces.FluidPort.html); the Modelica Association's own docs are the authoritative source, second hand). Risk: the level and the flow can disagree. Smallest experiment: the state-only version in a tick test, compared with a solver version, on the same drive.

---

## What I did not do

- No web page was opened in full; web results are second hand.
- No code, test or build; no OMSI file read; no OMSI script text copied.
- I did not review the spec for contradictions in general (another agent does that). I only named the conflicts that the owner's topics touch.
- I did not check the `heizung` units; they are not in the docs.
- The novelty claims are limited to the searches listed; they are not proof of absence.
