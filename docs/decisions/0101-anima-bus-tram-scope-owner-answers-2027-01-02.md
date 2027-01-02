# 0101: Anima bus and tram scope, owner answers, 2027-01-02

- **Status:** Accepted
- **Date:** 2027-01-02
- **Decided by:** the owner, in answer to the open questions of the scope research
- **Scope:** all 10 questions answered; question 5 by a later answer of the owner on 2027-01-02

## Context

[OPTS-252](../planning/issues/epics/OPTS-252-epic-vbl-as-a-complete-language.md) asks Anima to describe buses and trams.
The [scope research](../dev/research/anima-bus-tram-scope-2027-01-02.md) listed 145 functions and closed with ten
questions for the owner (its section 7), each with a recommendation. The owner answered them on 2027-01-02.
The question numbers below are those of that section.

## Decision

1. **Multiple traction.** "Traktion" means multiple traction. It is in scope: coupled units are driven from one cab.
2. **Tram types.** No specific type. The model stays generic.
3. **Traction.** Traction is dynamic physics, not declared curves with an engine library.
4. **Supply network.** The depth is deep.
5. **Drive of the first bus. Decided (owner's answer, 2027-01-02).** The first bus OPTS supports is a
   diesel-electric hybrid bus. It supports both diesel and electric drive.
6. **Train length and coupling.** The maximum train length is unlimited. Vehicles may couple during play.
7. **Train protection.** Several systems are represented, not one.
8. **Trolleybus, third rail, running without a wire.** All of them are in scope.
9. **Legal rules.** They are enforced in play and also reported.
10. **Failures and driver assistance.** Deep.

## Consequences

### Answer 3 differs from the recommendation

The research recommended that a pack declares curves and limits and that a library of the engine calculates forces
and currents. The owner chose dynamic physics. For the must-have list of the report this means:

- Curves are no longer enough to describe the traction drive. TD02 (inverter and motors of each bogie) and TD05
  (electric braking) need a state that develops over time: torque, current, voltage, speed and heat act on each other.
- The hand-over to the physics (language gap 2) becomes a precondition of the traction drive. Curves and tables
  (language gap 3) may still be needed for characteristic data, but they no longer settle how traction works.
- The report says that this recommendation matches the decided rule for connections, under which the engine solves
  the networks and Anima holds no equations for them (`docs/src/anima/04-time-and-rules.md`). Which part of the
  dynamic model a pack states and which part the engine calculates is not answered here. It is work for the
  specification parts.

### Priorities of the report that no longer fit

The report's priorities and counts are not recalculated here. The owner set no order of work. These rows are now in
scope in a way the report had put off:

| Answer | Rows marked "Later" in the report, or not a must before |
| :--- | :--- |
| 4 | CU05 (limit of the line current); CU02 with voltage under load |
| 6 | TR08 (coupling and uncoupling in service) |
| 7 | TK06 (train stop, point or continuous supervision) |
| 8 | CU07 (running without a wire), CU08 (third rail and ground supply); trolleybus with two poles |
| 10 | CU09, TO06 and other failure rows; driver assistance systems |

Readings made when this record was written, not further statements of the owner:

- For answer 4, "deep" is read as the deepest level the report offered (C): wire state for each section, a voltage
  that drops with load, and energy given back to other vehicles.
- For answer 10, "deep" is read as: failures and assistance systems belong to the model itself and are not put off
  to a later stage.

### Other effects

- Answers 1 and 6 confirm that a train is a thing of its own in the language (gap 1), with no fixed limit on the number
  of vehicles, and that the connection between couplers can change while driving (gap 6).
- Answer 2 means that no specification part may assume one direction, one floor height or one line voltage.
- Answer 8 answers the scope question on trolleybuses that the report names for
  [M-0162](../src/roadmap/phase-17/M-0162.md): they are in scope. No milestone is changed here.
- The bus drive model must cover a combustion engine, a generator, a traction battery or store, and an electric
  drive; which of these is the first slice is a follow-up question for the owner, not decided here.
- No Anima specification and no code changes with this record.
