# 0043: A bus stop's display shows the next departures from the timetable

| Field | Value |
| :--- | :--- |
| **Status** | decided |
| **Date** | 2026-12-02 |
| **Decided by** | agent `agent/scenery-dpi`, for the coordinator's review |
| **Scope** | Board item "Scripted scenery (dynamic passenger information) is not functional" (M-0099, M-0100); `busstopdisplay.osc` and the `GetArrBus*` callbacks |

## Context
The scenery script `busstopdisplay.osc` reads three callbacks, `GetArrBusLine`,
`GetArrBusTerminus` and `GetArrBusTimeDiff`, which no scenery engine answered: the callbacks
were neutral and the display stayed empty. Their signatures and the meaning of their argument
are not confirmed (Q-SC02, `docs/src/formats/text/scenery-scripts.md`). The data the sim already
has: the map's timetable (`Timetables`, the runs with their stops and scheduled times) and the
station id a placed `[busstop]` object carries (decision 0033).

## Options
A. Show the arrivals of the scheduled buses at the stop, from the live traffic (scheduled
   vehicles on the road). Needs the vehicles to exist; a bus far away would not be listed.
B. Index every run of the timetable by the station ids it calls at, once per map, and answer
   from that index at the session clock. No vehicle needed; the list is the timetable's.
C. Show a fixed text. Not a display of the stop's data.

## Decision
Option B. The index is `opts_traffic_schedule::StopBoards`, built once per map load from the
timetable. The display of a placed `[busstop]` object answers its three callbacks from it:

* **Station.** The object's ID code is the station id (decision 0033). Only scripted objects of
  a `[busstop]` `.sco` get the handler.
* **Next departures.** The runs whose line file and tour name run on the session's weekday
  (`line_runs_on`, `tour_runs_on`; decision 0015 applies: public holidays run as their weekday).
  Each departure is the run's scheduled departure from the stop, as a time of day. The list is
  the departures still to come, soonest first, wrapping at midnight; a run past midnight keeps
  the weekday of its start. "Departure" is used rather than "arrival" because the difference is
  the dwell (8 to 45 s) and the timetable gives both.
* **Arguments.** The argument is the position in that list (0 is the soonest). `GetArrBusLine`
  returns the run's line text, `GetArrBusTerminus` its destination text (the trip's title), and
  `GetArrBusTimeDiff` the waiting time in whole minutes.
* **Default.** Where the timetable has no departure at that position (no timetable, a stop the
  timetable does not name, or none on that weekday), the text is `--` and the time 0.
* **Clock.** The scenery object writes the scene clock (seconds of the day and the ISO weekday)
  into a shared cell at each tick; the handler reads it when the script asks.

## Consequences
* The display's data is the timetable, not the live buses. A bus that the traffic does not
  simulate still appears in the list.
* Unverified in game: the argument meaning (0-based position, or another index), the text
  layout of the display, and whether OMSI's own default is `--`. Those are open checks that need a
  game run on a map with `[busstop]` displays (for example Ahlheim).
* Tests: `opts-traffic-schedule` (`departures/tests.rs`: a stop with a timetable gives its next
  departure, an unnamed stop none, the count limit and the midnight wrap) and `opts-bevy`
  (`host_callbacks/stop_board/tests.rs`: the callbacks answer from the index, the default text
  for an unnamed stop and for a position past the list).
