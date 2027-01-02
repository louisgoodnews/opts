# What Anima must describe: functions of a real bus and a real tram (OPTS-252)

| Metadata | Value |
| :--- | :--- |
| **Issue** | [OPTS-252](../../planning/issues/epics/OPTS-252-epic-vbl-as-a-complete-language.md), parts OPTS-255 to OPTS-258 |
| **Date** | 2027-01-02 |
| **Question** | Which functions must Anima be able to describe, so that a pack can build a complete bus and a complete tram, including trams running in multiple ("in Traktion")? |
| **Scope** | Desk research. No language design, no change to the specification or the code. |
| **Status** | Research. Every recommendation and every priority here is a **proposal**. |

## 1. Result

The list has **145 functions in 16 systems**: 83 of a bus (many of them also apply to a tram) and 62 that only a
tram has. **47** are needed for a first bus and **64** for a first tram (24 of these are the same functions).
**23** have no model at all in `docs/src/`.

1. Most vehicle functions have some description in OPTS, but largely as *what an old vehicle's scripts do*. Doors, air,
   options and hand-shakes are also worked out as Anima examples.
2. The largest holes are the **train** (several vehicles with one driver), the **line supply**, **electric braking** and the
   **dead-man device**.
3. Nine gaps are in the language itself and touch many functions (section 4). They should be settled before single parts are
   written: curves, a mechanical connection, the hand-over to the physics, a train as a thing.

**What "Traktion" means.** The owner's words are "eine echte Tram (auch in Traktion)". In German tram operation this normally
means *multiple traction*: two or more coupled vehicles driven from one cab (Doppeltraktion). The research task read it as the
traction drive and its supply. This report covers both, and treats multiple traction as a must for the first tram (question 1 in section 7).

## 2. Method and limits

Evidence tags: **[repo]** read in the repository at `8b1f11f0`; **[read]** page read through a tool that returns its content in
condensed form; **[search]** search-result summary only, the page was not opened; **[bg]** general knowledge, not checked.

- **The legal texts were not opened.** The sites for German law, EU law and the UNECE regulations could not be reached from this
  session. What is said about them is [search]. Check the official text before a number goes into a rule or a test.
- EN standards and VDV documents are named by title only. Their content was not read.
- Wikipedia articles serve for how a thing works, not as proof of a legal duty.
- No text, file or asset of another simulator was used. The [repo] pages cited describe formats in our own words.
- State, inputs and outputs are a neutral proposal. They combine the source with general knowledge of vehicles, so a source in the
  table supports the function, not each unit or state.

## 3. Functions

**Priority.** *Bus*: must for a first bus. *Tram*: must for a first tram. *Bus + tram*: both. *Later*: neither.
"Must" means that the vehicle cannot be driven through a normal service in a believable way without it. It assumes a low-floor bus
and an articulated tram that can run in multiple.

**Coverage** is `page:line` in `docs/src/` (keys in section 8.1). It says where OPTS describes the function today, in whatever
form, not that Anima can express it. "none" means a search of `docs/src/` found no model. **Source** keys are in section 8.2.

### 3.1 Count

| System | Functions | Bus | Bus + tram | Tram | Later |
| :--- | ---: | ---: | ---: | ---: | ---: |
| Drive and energy store (DR) | 15 | 7 | 1 | 0 | 7 |
| Brakes and compressed air (BR) | 11 | 6 | 0 | 0 | 5 |
| Running gear, steering and articulation (RG) | 7 | 4 | 1 | 0 | 2 |
| Doors, boarding and accessibility (DO) | 11 | 1 | 5 | 0 | 5 |
| Low-voltage electrics and lights (EL) | 9 | 1 | 6 | 0 | 2 |
| Cab, view and sound (CV) | 7 | 2 | 3 | 0 | 2 |
| Cooling, heating and air conditioning (HV) | 5 | 1 | 1 | 0 | 3 |
| Passenger information, operation and fares (IN) | 10 | 1 | 5 | 0 | 4 |
| Driver safety, warnings and failures (SF) | 8 | 0 | 2 | 0 | 6 |
| Current collection and supply network (CU) | 10 | 0 | 0 | 6 | 4 |
| Traction drive (TD) | 8 | 0 | 0 | 7 | 1 |
| Tram brakes and adhesion (TB) | 9 | 0 | 0 | 7 | 2 |
| Train composition and multiple traction (TR) | 12 | 0 | 0 | 7 | 5 |
| Track, points, signals and train protection (TK) | 12 | 0 | 0 | 7 | 5 |
| Doors and stops of a tram (TS) | 5 | 0 | 0 | 2 | 3 |
| Operation and safety of a tram (TO) | 6 | 0 | 0 | 4 | 2 |
| **Total** | **145** | **23** | **24** | **40** | **58** |

### 3.2 Drive and energy store

Everything up to section 3.10 applies to a bus; rows marked *Bus + tram* apply to a tram in the same form.

| ID | Function | State | Inputs | Outputs | Coverage | Gap | Source | Priority |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| DR01 | **Start and stop of the drive** | off, accessory, ignition, starting, running, stopping | key or button, selector in neutral, supply voltage (V), start inhibit | drive ready (bool), starter current (A), speed (rpm) | VF:32, VF:85, A4:255 | No list of the modes that every drive shares (diesel and electric) | R100, BG | Bus |
| DR02 | **Combustion engine** | speed (rpm), torque (Nm), temperature (degC), running | accelerator 0..1, load torque (Nm), fuel, air temperature | torque (Nm), heat (W), fuel flow (l/h), sound | VF:41, VP:70, A1:101 | Anima has no curve type (ADR-0061 promises one) and no unit for inertia | BG | Bus |
| DR03 | **Automatic gearbox** | gear, converter or lock-up, shifting | selector, output speed (rpm), torque (Nm), kickdown | ratio, output torque (Nm), losses (W), shift jolt | VF:51, VP:81 | No mechanical connection (shaft) between parts: `Port` has air, current and heat only | M4 | Bus |
| DR04 | **Direction selector and its interlocks** | drive, neutral, reverse | driver's buttons, speed (km/h), brake pedal | direction, refusal with a reason | VF:78, VF:85 | The rule "reverse only near standstill" exists only as a fact about scripts | BG | Bus + tram |
| DR05 | **Electric motor and inverter of a bus** | torque (Nm), speed (rpm), temperature (degC), derating 0..1 | torque demand, battery voltage (V), limits | wheel torque (Nm), current (A), heat (W) | SG:43, FB:12 | Only a fuel-like store exists; no motor map, no voltage, no derating | M3 | Bus |
| DR06 | **Regenerative braking** | share of the demand 0..1, available or not | brake demand, charge level, battery temperature, ABS active | braking torque (Nm), charging current (A), stop-lamp request | none | Missing everywhere in OPTS; the blending with friction brakes is missing too | R13, M3 | Bus |
| DR07 | **Traction battery** | charge 0..1, energy (kWh), voltage (V), temperature (degC), power limits (kW) | current (A), cooling, age | voltage (V), limits (kW), warnings | FB:12, FB:35 | Charge counts in "units", not in kWh; no voltage, temperature or limits | M3, R100 | Bus |
| DR08 | **Charging by cable in the depot** | unplugged, plugged, charging, full, fault | plug, station power (kW), charge level | charging power (kW), drive-off lock | FB:54 | The depot model fills a tank; no plug, no power, no lock against driving off | M3, W8, R100 | Later |
| DR09 | **Charging by pantograph at a stop** | collector down, rising, contact, charging, lowering | request, position at the mast (m), parking brake, station | charging power (kW), drive-off lock | none | Missing; needs a handshake with a place in the world (A4:158 offers the form) | M3, W8 | Later |
| DR10 | **Fuel and additives** | fuel (l), AdBlue (l), filling | flow (l/h), filling place | level 0..1, range, low warning | FB:12, FB:54, VF:47 | `Fuel` as a medium was put off until a vehicle needs it (A4:434); a diesel bus is that vehicle | BG | Bus |
| DR11 | **Auxiliary consumers of the drive** | on or off for each, load (kW) | compressor, steering pump, alternator, fan, climate | load on engine or battery (kW) | SG:48 | No energy balance: no auxiliary changes the consumption | BG | Later |
| DR12 | **Hybrid, start-stop and fuel cell** | electric, combined, charging, engine off at the stop | charge, speed, door release, climate demand | engine start or stop, split of the torque | SG:43 | Kind named in the generator; no behaviour described | M3, M4 | Later |
| DR13 | **Trolleybus current collection** | each pole: on the wire, off, tied down; auxiliary drive | wire position, lateral offset (m), ropes, line voltage (V) | current (A), loss of supply, drive mode | SG:43 | The HUD knows a trolleybus kind, but no model has two poles, dewirement or wire switches | W7 | Later |
| DR14 | **Exhaust treatment** | soot load 0..1, regeneration | temperature, load, driver's command | warning, torque reduction | none | Missing | BG | Later |
| DR15 | **Road speed limiter** | limit (km/h), active | speed (km/h), variant of the vehicle | torque cap | VF:341 | Only a warning lamp is described, not a cap | GSR, BG | Later |

### 3.3 Brakes and compressed air

| ID | Function | State | Inputs | Outputs | Coverage | Gap | Source | Priority |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| BR01 | **Service brake in two circuits** | pedal 0..1, pressure of each circuit (bar), force of each axle (kN) | pedal, axle loads (N), reservoir pressure | brake torque at each wheel (Nm), stop-lamp request | VF:94, VP:105, VD:60 | Circuits and the blend with retarder or regeneration are not described as one demand | R13 | Bus |
| BR02 | **Compressed air supply** | reservoirs (bar), compressor, dryer | compressor drive, consumers (l/min), leaks | pressures (bar), low-pressure warning, drive-off lock | QA:7, QA:13, VF:97, A4:353 | No air system in the host, by design: each vehicle brings it. Parts are possible with `Port`; no catalogue of reservoirs and protection valves | R13, BG | Bus |
| BR03 | **Parking brake by spring force** | released, applied, emergency release | hand lever, spring-chamber pressure (bar) | brake torque without air (Nm), lamp, warning | VF:103, VP:117 | The physics locks the axle; the release that depends on air pressure is missing | R13 | Bus |
| BR04 | **Stop brake** | off, applied, fault, emergency release | switch, door state, door release, kneeling, articulation protection | brake pressure (bar), drive inhibit | VF:110 | Not in the OPTS model; the link to doors exists only in scripts | W3, M2 | Bus |
| BR05 | **Retarder (endurance brake)** | stage, torque (Nm), oil temperature (degC) | lever, brake pedal, speed (rpm), coolant temperature | negative torque (Nm), heat into the coolant (W), stop-lamp request | VF:60, VP:111 | Loss of torque when hot is missing; coolant is not a medium yet (A4:378) | M4, R13 | Bus |
| BR06 | **Anti-lock system (ABS)** | inactive, active for each wheel, fault | wheel speeds (rad/s), vehicle speed (m/s) | pressure modulation for each wheel, lamp | VF:117, SET:234 | Host aid, off by default; no Anima part, no switch-off of retarder or regeneration | R13 | Bus |
| BR07 | **Traction control (ASR)** | inactive, active, switched off | wheel speeds of the driven axle, torque | torque cut 0..1, brake on one wheel, lamp | VF:117, SET:235 | As ABS | BG | Later |
| BR08 | **Hill start and roll-back aid** | off, holding, releasing | slope, pedals, torque at the wheels | brake hold | VD:66 | Physics holds on a slope; no driver aid | BG | Later |
| BR09 | **Automatic emergency braking and stability** | ready, warning, braking, off | distance (m), closing speed (m/s), yaw rate (rad/s) | brake demand, warning | none | Missing | GSR | Later |
| BR10 | **Loss of a brake circuit** | intact, circuit 1 lost, circuit 2 lost | leak, valve failure | remaining brake force (kN), warning | BD:45 | No brake failure class in the breakdown memo | R13 | Later |
| BR11 | **Brake temperature and wear** | temperature (degC), lining 0..1 | braking power (W), cooling | fade factor 0..1, warning, sound | none | Missing | R13, BG | Later |

### 3.4 Running gear, steering and articulation

| ID | Function | State | Inputs | Outputs | Coverage | Gap | Source | Priority |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| RG01 | **Steering with power assistance** | wheel angle (deg), assistance available | steering wheel, speed (km/h), pressure or current for the assistance | road-wheel angles (rad), effort | VP:37, VP:58 | No loss of assistance, no effort | R79, BG | Bus |
| RG02 | **Additional steered axle** | angle (deg), locked | front angle, speed (km/h), reverse | angle of the axle (rad) | VP:39 | Named, not modelled as a part | BG | Later |
| RG03 | **Air suspension and level control** | bellows pressure (bar) at each corner, level (mm) | load (N), target level, air supply | ride height (mm), air use (l/min), axle load (N) | QA:30, VF:155, VD:47 | The host scales springs; no air bellows and no level control as parts | W2 | Bus |
| RG04 | **Kneeling** | normal, lowering, lowered, rising, fault | switch, standstill, door state, air | level on the door side (mm), drive inhibit or speed cap, lamp, sound | QS:13, QA:25, VF:155 | Works through a script's spring factor; no Anima part. VF:161 ("nothing consumes it today") is out of date | R107, W2 | Bus |
| RG05 | **Articulation joint and its protection** | angle (deg), damping stage, warning, blocked | angle, angle speed, reverse, speed (km/h) | damping moment (Nm), torque cut, stop brake, warning | VF:363, VP:184, VP:191 | The limit angle exists; damping and the protective reaction do not. Must only if the first bus is articulated, like the example car `Musterbus_18` | W3 | Bus |
| RG06 | **Tyres and grip** | pressure (bar), temperature, grip factor | load (N), road state, wear | force limit (N), pressure warning | VP:132, VD:70 | One grip value for the road; no pressure | GSR | Later |
| RG07 | **Axle load and passenger mass** | mass of people (kg), load of each axle (kN) | passenger count, positions | mass, centre of gravity, overload warning | VP:156 | Built in the host; a following unit gets no axle load from its people | BG | Bus + tram |

### 3.5 Doors, boarding and accessibility

| ID | Function | State | Inputs | Outputs | Coverage | Gap | Source | Priority |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| DO01 | **Movement of a passenger door** | closed, opening, open, closing, blocked; position 0..1 of each leaf | command, air or current, obstacle | position, air use (l/min), sound, free width (m) | VF:137, A1:236, A1:262 | Best covered function: `Door` is the example of the specification | R107 | Bus + tram |
| DO02 | **Door release and door command** | locked, released, open by button, closed by the driver | driver's button for each door, passenger button, speed (km/h) | release for each door, lamp at the button | REQ:33, VF:146 | The host blocks the door buttons above 3 km/h. No trait for "release": a door can be opened, not released | R107, B43 | Bus + tram |
| DO03 | **Obstruction protection** | clear, obstructed, reopening, held | closing force (N), light barrier, pressure edge | reverse the movement, repeat, message | VF:153, PX:33, A4:138 | The error `DoorBlocked` exists; retry, force limit and light barrier do not | R107, B43 | Bus + tram |
| DO04 | **Drive-off interlock with open doors** | free, blocked, bypassed | all door states, ramp, kneeling, charging plug | torque inhibit, stop brake, lamp | VF:113, VF:141 | No general "inhibit with reasons" that several parts can hold at once | W3, M2 | Bus + tram |
| DO05 | **Emergency opening of a door** | sealed, pulled | handle inside or outside, speed (km/h) | door free to move, alarm, drive inhibit | none | Missing | R107, B43 | Later |
| DO06 | **Driver's door, or front leaf alone** | as a passenger door, lockable | driver's button, key from outside | access for the driver, first leaf opens alone | VF:137 | Selection of a leaf is not in the trait `Door` | BG | Bus |
| DO07 | **Wheelchair ramp** | stowed, moving, deployed, blocked | driver's button or hand, door open, kneeling, height of the kerb (mm) | ramp angle (deg), drive inhibit, warning sound | VF:155 | No part, and no passenger who needs it | R107 | Later |
| DO08 | **Stop request** | none, requested, for each door | passenger buttons, doors opened | lamp, sound, display text | REQ:29, VF:146, PX:30 | Works through scripts; Anima needs the passenger side as an event | BG | Bus + tram |
| DO09 | **Request for pram or wheelchair** | none, requested | special button | lamp for the driver, longer opening | VF:149 | Only the trigger name is known | R107 | Later |
| DO10 | **Automatic closing by time** | waiting, closing | time since the last person (s), light barrier | close command | none | Missing | BG | Later |
| DO11 | **Counting passengers** | people in, out, aboard | door sensors | counts for each door, load level | PX:28, PX:33 | The host knows the truth; no sensor with errors | N1 | Later |

### 3.6 Low-voltage electrics and lights

| ID | Function | State | Inputs | Outputs | Coverage | Gap | Source | Priority |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| EL01 | **Low-voltage supply (24 V)** | battery voltage (V), charge (Ah), generator or converter on | consumers (A), charging current (A) | bus voltage (V), undervoltage cut-off | SG:48, VF:32, A4:373 | `Port<Current>` fits; no list of circuits and fuses | BG | Bus + tram |
| EL02 | **Main switch and modes of the cab** | off, parking, ready, driving | key, switch, staff card | supply of each circuit | VF:34, VC:10 | Differs for each vehicle; no common trait | BG | Bus + tram |
| EL03 | **Position, dipped and high beam, fog and day lights** | off or on for each, automatic mode | switch, brightness, high-beam lever | lamps, indicator on the dashboard | VF:165, MOD:304, MOD:335 | Anima has no units for light (lm, cd, lx) | R48 | Bus + tram |
| EL04 | **Direction indicators and hazard lights** | off, left, right, hazard; phase of the flasher | lever, hazard switch, self-cancelling | lamps in step, click, control lamp | VF:172 | In step over all units of a train: not described | R48, B40 | Bus + tram |
| EL05 | **Stop lamps** | off, on | pedal, retarder or regeneration, stop brake | lamps | VF:179 | Request from wear-free brakes is not described | R48, R13, B40 | Bus + tram |
| EL06 | **Reversing lamp and warning sound** | off, on | reverse selected | lamp, sound, camera picture | VF:179 | Sound and camera are not linked to the gear | R48 | Bus |
| EL07 | **Passenger compartment lighting** | off, dimmed, full, emergency; door area separately | switch, brightness, door state, supply | brightness of each zone 0..1 | VF:186, MOD:360 | No emergency state, no zones | B45 | Bus + tram |
| EL08 | **Cab and dashboard lighting** | level 0..1 | dimmer, main light | brightness | VF:186 | No part described | BG | Later |
| EL09 | **Lamp failure** | intact, failed | hours of use, voltage | missing light, message | VF:193, BD:51 | Put off in the breakdown memo | R48 | Later |

### 3.7 Cab, view and sound

| ID | Function | State | Inputs | Outputs | Coverage | Gap | Source | Priority |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| CV01 | **Instruments and control lamps** | value of each gauge, lamp off, on, flashing | speed (km/h), pressures (bar), temperatures, charge | needle angle, lamp, text | VF:327, MOD:160 | No rule for the order of messages when several are active | R13, BG | Bus + tram |
| CV02 | **Wipers and washers** | off, interval, slow, fast, wash; position 0..1 | lever, rain, supply | blade position, cleared glass, sound | VF:276 | No part in Anima | BG | Bus + tram |
| CV03 | **Mirrors, cameras and monitor** | position, folded, heated, picture chosen | adjusters, gear, door state | picture, heating load (W) | BUS:253 | Heating and choice of picture missing | R46 | Bus |
| CV04 | **Windscreen fogging and defrosting** | water film 0..1 | air temperature, humidity, blower, heated glass | visibility 0..1 | VF:268, VAR:232 | Anima has no unit for humidity | BG | Later |
| CV05 | **Horn** | off, sounding | button, supply or air | sound | VF:355 | Small | BG | Bus |
| CV06 | **Driver's seat, steering column, sun blind, driver's barrier** | positions | adjusters, air | eye point (m), view | VAR:172 | Only a seat height variable is known | BG | Later |
| CV07 | **Sounds of parts** | playing, pitch, level (dB) | speed (rpm), load, position, events | sound at a place | SND:100, SND:209, A3:99 | Needs the same curves as the drive | BG | Bus + tram |

### 3.8 Cooling, heating and air conditioning

| ID | Function | State | Inputs | Outputs | Coverage | Gap | Source | Priority |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| HV01 | **Coolant circuit of drive and battery** | temperature (degC), flow (l/min), fan stage | waste heat (W), air flow, pump | heat to the cabin or outside (W), overheat warning, derating | VF:41, A4:378 | Coolant is decided as the next medium but is not in the table | M3, M4 | Bus |
| HV02 | **Cabin temperature** | temperature (degC), humidity | outside air, sun (W), people, doors open, heating | temperature for passengers and display | CLI:23, VF:259, QS:17 | A simple cabin model exists, not joined to the game. No unit for heat capacity or heat transfer; W and degC exist | B45, N2 | Later |
| HV03 | **Heating of passengers' and driver's area** | off, stage or target (degC), auxiliary heater burning | switch, coolant temperature, current, fuel | heat (W), energy use (kW) | QS:17, VF:259 | Works in scripts of a diesel bus; no part described, trams have none | B45 | Bus + tram |
| HV04 | **Ventilation and roof hatches** | blower stage, hatch position | switches, rain | air exchange (m3/s), sound | VF:259 | No part described | B45 | Later |
| HV05 | **Air conditioning or heat pump** | off, cooling, heating, defrosting | target (degC), outside temperature, supply | heat moved (W), electrical load (kW) | CLI:23, VF:259, A2:115 | The option is the example of the specification; its behaviour is not described | N2, BG | Later |

### 3.9 Passenger information, operation and fares

| ID | Function | State | Inputs | Outputs | Coverage | Gap | Source | Priority |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| IN01 | **On-board computer** | logged off, line and course chosen, running, diverted, fault | keys, staff number, duty, position (m) | line, route, next stop, delay (s) | VF:203, VF:221, HOF:239, TT:117 | No neutral trait; today one old device family gives the form | N3 | Bus + tram |
| IN02 | **Destination and line displays outside** | text or picture for each display, page, fault | line, destination, special texts, dead pixels | picture, sides and ends of each unit | VF:318, HOF:140, A1:56 | Text type exists; drawing and fonts of a display do not | N3, BG | Bus + tram |
| IN03 | **Displays inside** | next stop, list, stop requested, connections | computer, stop request, doors | picture | VF:302 | As above | N3 | Bus + tram |
| IN04 | **Stop announcements** | idle, chime, speaking, queue | position, doors, driver's button | sound inside or outside, volume (dB) | VF:293, A4:343 | `say` is for people; an announcement device is not described | N3 | Bus + tram |
| IN05 | **Radio, intercom and passenger alarm** | idle, calling, connected | button of driver or passenger, control centre | call, alarm, message | VF:309 | No control centre in OPTS | BG | Later |
| IN06 | **Priority request at traffic lights** | none, announced, granted, passed | position (m), line, delay (s), door closed | request with direction, answer | VAR:177, A4:160 | The form is the example of the specification; approach points and telegrams are missing | L3 | Bus + tram |
| IN07 | **Ticket sale by the driver** | idle, choosing, paying, printing, fault | buttons, fare table, money | ticket, change, receipt | QS:20, QS:28, PX:55, TP:15, MON:84 | The sale works for a passenger; the driver's side is specified, not built | N3 | Bus |
| IN08 | **Validator and card reader** | ready, reading, accepted, refused, fault | ticket or card, place and time | stamp, sound, lamp | CAB:283, PX:18 | A place in the cabin only; no behaviour | N3 | Later |
| IN09 | **Ticket machine in the vehicle** | ready, selling, paying, printing, fault | passenger, coins or card | ticket, change | A4:258 | The state machine is the example of the specification | N3 | Later |
| IN10 | **Video surveillance** | recording, fault | supply, alarm | picture for the driver | none | Missing | BG | Later |

### 3.10 Driver safety, warnings and failures

| ID | Function | State | Inputs | Outputs | Coverage | Gap | Source | Priority |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| SF01 | **Warnings and messages with a rank** | inactive, active, acknowledged | limits of all parts | lamp, text, sound, order | VF:341, FB:17 | No common list of messages with ranks (stop now, go to the depot, note) | R13, BG | Bus + tram |
| SF02 | **Failures of components** | intact, degraded, failed; cause | distance (km), hours, load, chance | changed limits, message | BD:45, A2:67, A2:224 | One class exists (electrics). Anima has `failing with` and `condition`, but nothing for wear by use | BG | Bus + tram |
| SF03 | **Repair, reset and bypass** | fault stored, reset, bypassed (sealed switch) | driver's action, workshop | part works again or with limits | BD:68 | No bypass switches | W3 | Later |
| SF04 | **Speed assistance and driver alertness** | ready, warning, off | speed limit (km/h), steering, time of driving | warning, sound | SET:101, SET:102, VF:341 | The game has a cruise control and a lane hint for the bus. The limit of the road does not reach the vehicle | GSR | Later |
| SF05 | **Blind-spot and moving-off warning** | ready, informing, warning | people and bicycles near (m), speed (km/h) | lamp, sound | none | Missing | GSR | Later |
| SF06 | **Driving data recorder** | recording | speed (km/h), brake, doors, signals, time | record of the trip | none | Missing; also useful for the score of a drive | B33, BG | Later |
| SF07 | **Fire and heat detection** | normal, warning, alarm, extinguished | temperature (degC) in the engine bay | alarm, drive stop | none | Missing | R107 | Later |
| SF08 | **Emergency exits and evacuation** | closed, opened | passengers, driver | exits open, alarm | none | Missing | R107, B33 | Later |

### 3.11 Current collection and supply network

From here on the functions belong to a tram only.

| ID | Function | State | Inputs | Outputs | Coverage | Gap | Source | Priority |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| CU01 | **Pantograph** | down, rising, in contact, lowering, fault; height (m) | switch, wire height (m), air or motor, which cab leads | contact (bool), contact force (N), arcs, sound | PAN:24, VF:378, RV:113 | A first model exists (lowered, raising, raised, lowering) but is not joined to the game. No contact force, arc or wire height | B39, W4, N4 | Tram |
| CU02 | **Voltage of the line section** | live, dead, earthed; voltage (V) | substation, loads of all vehicles in the section (A), distance (m) | voltage at the collector (V), undervoltage and overvoltage | PAN:24, RV:36, A4:373 | The first model knows "wire there" and a voltage; no section, no load, no drop. In Anima `connect` is fixed when a thing is built; a moving contact is not possible | N5, W1 | Tram |
| CU03 | **Gap between sections (section insulator)** | powered, bridged, in the gap | position (m), current (A) | short loss of supply, arc if under power, drive trip | SLI:283 | Known as a code of the old data; no neutral object | W1, W4 | Tram |
| CU04 | **Line breaker and pre-charging** | open, pre-charging, closed, tripped | switch, voltage (V), current (A), fault | traction supply on (bool), trip message | none | Missing | BG | Tram |
| CU05 | **Limit of the line current** | free, limited | voltage (V), current (A), number of coupled vehicles | cap of traction power (kW) | PAN:24 | One power cap for a train; nothing that depends on voltage or the number of vehicles. Decides how a train in multiple traction accelerates | L1, N5 | Later |
| CU06 | **Auxiliary converter and low-voltage battery** | running, off; battery charge (Ah) | line voltage (V), auxiliary loads (kW) | 24 V supply, three-phase supply, emergency supply time (min) | RV:119, SG:48 | No converter; loss of the line has no effect on lights or doors | B40, B45 | Tram |
| CU07 | **Running without an overhead line (battery or capacitor)** | line mode, store mode, charging; energy (kWh) | store, zone without wire, pantograph down | power limit (kW), range (km), charging at stops | FB:12 | One simple store without voltage or power limit; no zones | L2 | Later |
| CU08 | **Third rail and supply from the ground** | shoe in contact, in a gap; segment live | position, segment control | voltage (V), gaps | SLI:260, BUS:454 | The track block has voltage and type, but is used as a code channel | W5 | Later |
| CU09 | **Ice on the wire and wear of the collector** | ice 0..1, strip wear 0..1 | weather, traffic, contact force (N) | arcs, loss of power, sound, automatic lowering | none | Missing | W4 | Later |
| CU10 | **Several pantographs in one train** | which are up | coupling state, section gaps, switch | current for each (A), rule against bridging two sections | RV:119 | No rule for a train | W4, W6 | Tram |

### 3.12 Traction drive

| ID | Function | State | Inputs | Outputs | Coverage | Gap | Source | Priority |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| TD01 | **Drive and brake controller** | position -1..1, notch, emergency position | driver's hand, active cab, dead-man device | demand for the whole train | VC:16, VC:24, RV:80 | Host lever exists; no neutral demand that units share | B38 | Tram |
| TD02 | **Traction inverter and motors of each bogie** | torque (Nm), current (A), temperature (degC), cut out | demand, line voltage (V), wheel speed | tractive effort (kN), current (A), heat (W), sound (Hz) | RV:34, RV:79, VF:69 | One effort with one power limit for the train; assumed constants; no cut-out of one bogie | M1, L1 | Tram |
| TD03 | **Limited change of effort (jerk)** | present effort (kN) | demand, limit (m/s3) | smooth effort | none | Missing in the rail model; Anima has no unit for jerk | B36, B38, N6 | Tram |
| TD04 | **Wheel slip control when driving** | grip, slipping for each axle | axle speeds (rad/s), rail state | effort cut, sanding | RV:34 | A limit by adhesion exists; no slip state | B36, BG | Tram |
| TD05 | **Electric brake into line, resistor or store** | share of each path, resistor temperature (degC) | brake demand, line voltage (V), store | brake effort (kN), current back (A), heat (W) | none | Missing everywhere in OPTS | L1, W7 | Tram |
| TD06 | **Traction inhibit chain** | free, or blocked with reasons | doors, brakes, dead-man device, direction, coupler, supply | traction allowed (bool), message | VF:141 | As the bus interlock, over the whole train | B38, B43 | Tram |
| TD07 | **Travel direction** | forward, neutral, backward | direction switch of the active cab, standstill | sign of effort in each unit, end lights | RV:80, RV:120, VC:19 | A turned unit needs the opposite sign; solved in the host only | W6, B40 | Tram |
| TD08 | **Speed limitation and speed hold** | limit (km/h), active | speed, mode (shunting, washing, coupling) | effort cap | RV:79, SLI:283 | One fixed top speed; no modes | B50, B36 | Later |

### 3.13 Tram brakes and adhesion

| ID | Function | State | Inputs | Outputs | Coverage | Gap | Source | Priority |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| TB01 | **Blending of the service brake** | demand, share of electric and friction brake | controller, speed (m/s), electric brake available, load (kg) | effort of each bogie (kN) | RV:34, RV:123 | One brake force; no share and no replacement when the electric brake fails | B36, N6 | Tram |
| TB02 | **Friction brake (spring applied, or hydraulic)** | released, applied; pressure (bar) | demand, hydraulic or electric release | effort (kN) | VF:128 | No hydraulic medium and no spring-applied unit | B36, N6 | Tram |
| TB03 | **Magnetic track brake** | off, on for each bogie | emergency brake, button, slip, battery voltage (V) | effort (kN) that does not depend on wheel grip, load (A), sound | RV:79, VF:128, SG:45 | No part; the host has an emergency brake rate without it | B36, W9 | Tram |
| TB04 | **Holding brake and parking brake** | released, holding, parked | standstill, effort, switch, slope | hold without roll-back | RV:79, VC:38 | Hold exists; release against effort does not | B36 | Tram |
| TB05 | **Levels of emergency braking** | none, by driver, by device, by passenger | controller, button, dead-man device, train stop, coupling lost | all brakes, sand, bell, hazard lights, traction off | RV:79, VF:128 | No levels with a cause and a rule for release | B36, B38, B40 | Tram |
| TB06 | **Sanding** | off, on; sand (kg) | button, slip, emergency brake, direction | grip factor, sand used | VF:128, SG:45 | No part; grip is not changed by sand | B36 | Tram |
| TB07 | **Wheel slide protection when braking** | grip, sliding for each axle | axle speeds (rad/s) | brake modulation, sand, track brake | none | Missing for rail | B36, N6 | Tram |
| TB08 | **Passenger emergency brake with override** | sealed, pulled, overridden | handle, place of the train (tunnel, open line, stop) | brake or message to the driver | none | Missing; the rule depends on the place | B36 | Later |
| TB09 | **Brake test and cut-out of a brake** | not tested, passed, failed; cut out | driver's routine, unit | release to drive, lower speed limit (km/h) | none | Missing | B36 | Later |

### 3.14 Train composition and multiple traction

| ID | Function | State | Inputs | Outputs | Coverage | Gap | Source | Priority |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| TR01 | **Articulated units on bogies** | pose of each unit, joint angles (deg) | track, positions of the bogies (m) | pose, passage, clearance in curves | RV:33, RV:87, BUS:451, BUS:359 | Built in the host; Anima has no way to say "these sections form one vehicle" | B34, BG | Tram |
| TR02 | **Coupler** | free, mechanically coupled, electrically coupled, folded away | approach speed (km/h), command, alignment | connection of force, air, current and data | BUS:359, BUS:455 | Coupling only when the train is created; Anima says what coupled vehicles see (A3:76), not how they couple | W6 | Tram |
| TR03 | **Composition of the train** | ordered list of vehicles with orientation, length (m), mass (kg) | coupling, uncoupling, formation | count, length, positions, end vehicles | ZUG:15, RV:91, A3:76 | No type for a train in Anima: who owns shared state is open | W6, B55 | Tram |
| TR04 | **Control of all vehicles from one cab** | leading, led, passive, isolated | demand, direction, pantograph, lights, doors, sand | the same command in every vehicle | VF:370, RV:118, RV:159 | Works as copied variables. Anima lets coupled vehicles see each other at once (A3:76), but has no command for a whole train | W6, B36 | Tram |
| TR05 | **Activation of one cab out of several** | none, active, occupied for each cab | key or card, standstill, other cabs | exactly one active cab, head and tail lights | RV:119, RV:120, RV:159, VC:21 | "Exactly one in the train" cannot be said today except by hand | W10, B40 | Tram |
| TR06 | **Change of ends at the terminus** | closing down, walking, starting up | driver, both cabs, time (s) | other cab active, displays and lights turned | VC:21, RV:111 | A key exists; sequence and saved state do not | W10 | Tram |
| TR07 | **State of the train in every cab** | all closed, all released, fault in vehicle n | each vehicle's doors, brakes, faults | summary for the driver | RV:118, RV:157 | "All" and "any" over a train need a rule for a vehicle that does not answer | B43, B36 | Tram |
| TR08 | **Coupling and uncoupling in service** | separate, coupling, coupled, uncoupling | driver, staff, standstill, mode | new train, timetable and displays follow | RV:155 | Not in the formation editor's goals; needs moving of ownership at run time | W6 | Later |
| TR09 | **Unwanted separation of the train** | joined, parted | coupler force (kN), break | emergency brake in both parts, message | none | Missing; OPTS avoids one cause by refusing an unsafe point (RV:109) | B36, BG | Later |
| TR10 | **Towing and driving with a failed vehicle** | powered, hauled, brakes isolated | fault, tow coupler, bypass | mass without effort, speed limit | RV:162 | Listed as open for passive vehicles | B36, W6 | Later |
| TR11 | **Coupler forces and jolts** | force (kN), play (mm) | efforts, masses, slope | forces, jolt, sound | RV:34, VP:180 | Named in the design, not built | BG | Later |
| TR12 | **Trailer car or vehicle without a cab** | motor car, trailer, powered without a cab | train | mass, brakes, doors without control | RV:81, ZUG:15 | Data exist; no kind in Anima | W6, W10 | Later |

### 3.15 Track, points, signals and train protection

| ID | Function | State | Inputs | Outputs | Coverage | Gap | Source | Priority |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| TK01 | **Guidance by the track** | position (m), direction, curve, gradient, cant | track graph, speed (m/s) | pose, curve resistance (N), lateral acceleration (m/s2) | RV:32, RV:77 | Host function; scripts need read access to what lies ahead | B50, BG | Tram |
| TK02 | **Setting of points** | straight, left, right, moving, fault | route, driver's button, radio or loop, hand iron | position, demand refused when occupied | RV:83, RV:109, SCO:398 | Keys and automatic choice exist; no request from the vehicle as a message | W11, L3 | Tram |
| TK03 | **Lock and indicator of points** | locked, free; signal shown | occupancy, position detected | permission, speed limit over unlocked points (km/h) | RV:109, SCO:395 | Lock by signal phase is listed as missing | B50, B51 | Tram |
| TK04 | **Driving signals for trams** | stop, straight, right, left, stop expected | junction controller, requests | permission for the movement | SCO:330, SCO:334, RV:42 | Road phases exist; tram signal aspects do not | B51, B21 | Tram |
| TK05 | **Running on sight and running under train protection** | on sight, protected, degraded | section, tunnel, line speed (km/h) | who keeps the distance, allowed speed | RV:42, RV:46 | No blocks for the player; the rule changes with the place | B49, B22 | Tram |
| TK06 | **Train stop, point or continuous supervision** | clear, armed, tripped, bypassed | signal aspect, speed (km/h), track magnet or balise | emergency brake, message, bypass count | VF:133, SLI:283 | Only codes in the track; no neutral device and no signal input | W12, B22, B49 | Later |
| TK07 | **Speed limits and signs along the line** | limit now and ahead (km/h) | signs, points, curves, platforms | limit for the cab display and supervision | SLI:283, RV:46 | Limits for AI only | B50 | Tram |
| TK08 | **Single track and block occupancy** | free, occupied, direction set | trains, axle counters or loops | permission signal | RV:46, RV:83 | Listed as missing | B49 | Later |
| TK09 | **Level crossing** | open, closing, closed, fault | approach, signal | permission for tram and road | RV:51 | Design only | B51 | Later |
| TK10 | **Priority at junctions** | none, requested, granted | approach, doors closed at the stop, delay (s) | phase change | VAR:177, RV:110, A4:160 | Same function as for the bus, with points and doors as conditions | L3 | Tram |
| TK11 | **Irregular rail, noise and flange grease** | wear, wetness, squeal 0..1 | curve radius (m), speed, weather | vibration, sound, grip | RV:35, RV:121, BUS:452 | Listed as missing | BG | Later |
| TK12 | **Clearance and minimum curve radius** | allowed, violated | vehicle outline (m), radius (m) | warning in the editor | RV:114 | Warning planned | B34 | Later |

### 3.16 Doors and stops of a tram

| ID | Function | State | Inputs | Outputs | Coverage | Gap | Source | Priority |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| TS01 | **Release by side** | none, left, right | active cab, direction, platform side, standstill | release of the doors of one side in the whole train | RV:111, RV:112, VF:137 | Side belongs to the travel direction, not to the vehicle; no trait for it | B43, W10 | Tram |
| TS02 | **Closing and "all doors closed" of a train** | open, closing, closed, one fault | close command, every door of every vehicle | signal to the driver, traction allowed | RV:157, VF:144 | See the state of the train; a silent vehicle must count as open | B43 | Tram |
| TS03 | **Platform shorter than the train** | doors at the platform, doors outside | stop position (m), length (m) of train and platform | doors that stay locked | RV:112, PX:46 | Only a warning for map builders | B43, B55 | Later |
| TS04 | **Folding step or gap bridge** | retracted, extended, blocked | height and gap of the platform (mm), side | step position, door waits for it | none | Missing | N7 | Later |
| TS05 | **Departure procedure** | waiting, request, permitted, leaving | driver's view, staff or signal, doors, signal ahead | departure allowed | none | Missing; the signal group for dispatch exists in the rules | B51, B43 | Later |

### 3.17 Operation and safety of a tram

| ID | Function | State | Inputs | Outputs | Coverage | Gap | Source | Priority |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| TO01 | **Dead-man device** | held, released, warning, braking | pedal or handle, time (s), distance (m), speed (km/h) | warning sound, brake to standstill | none | Missing in OPTS. Required by law for passenger vehicles in Germany | B38, W13 | Tram |
| TO02 | **Warning bell and horn** | off, sounding | pedal, button, emergency brake | sound, independent of the line voltage | VF:355 | Sound only; the link to the emergency brake is missing | B40 | Tram |
| TO03 | **Head, tail, stop, turn and hazard signals of a train** | signal for each end | active cab, direction, brake, coupling | lamps at both ends, none at a coupled end | VF:172, VF:375 | Needs the knowledge which end is free | B40 | Tram |
| TO04 | **Start-up and shut-down of the vehicle** | cold, battery on, pantograph up, ready, parked | driver's routine, supply | each stage for the whole train | RV:119, VF:34 | The stages are known for one vehicle only | B36, BG | Tram |
| TO05 | **Loss of the line voltage in service** | normal, on battery, shut down | line, battery (Ah), time (s) | emergency light, doors, radio, brakes still work | SLI:283 | No reaction except a trip of the drive | B40, B45 | Later |
| TO06 | **Fault in one vehicle of a train** | normal, limited, isolated | faults of each part | remaining effort, speed limit, message with vehicle number | BD:45, RV:159 | The breakdown model knows one vehicle | B36 | Later |

## 4. Gaps in the language itself

These are not missing vehicle functions. They are things that many functions above need and that the specification (parts 1 to 4) does not have.
The order is the proposed order of work.

| # | Gap | Evidence | Functions that need it |
| ---: | :--- | :--- | :--- |
| 1 | **A train.** Coupled vehicles "become parts of one train" and see each other at once, but no construct says who leads, who owns shared state, what "all doors closed" means when a vehicle does not answer, or how a command reaches every vehicle | [A3:76](../../src/anima/03-world.md) | TR01 to TR12, TS01, TS02, TO03, CU10 |
| 2 | **The hand-over to the physics.** Physics runs before the scripts of a tick, but it is not written how a part hands over wheel torque and brake force or reads wheel speed, load and slip | [A3:47](../../src/anima/03-world.md), [VD:70](../../src/simulation/vehicle-dynamics.md) | DR, BR, RG, TD, TB |
| 3 | **Curves and tables.** ADR-0061 promises them in `std`; parts 1 to 4 do not define them | [ADR-0061:358 and :374](../../src/adr/0061-anima-language.md) | DR02, DR05, BR05, TD02, CV07 |
| 4 | **A mechanical connection** (torque and rotation) between engine, gearbox, axle and auxiliaries | [A4:370](../../src/anima/04-time-and-rules.md) | DR02, DR03, DR11, BR05 |
| 5 | **More media**: coolant (decided as next), fuel (decided to wait for a vehicle that needs it), hydraulic oil (trams without compressed air) | [A4:378, A4:434](../../src/anima/04-time-and-rules.md) | HV01, DR10, TB02 |
| 6 | **A connection that changes while driving**: pantograph to wire, charger to bus, coupler to coupler. Today `connect` joins parts of one thing when it is built | [A4:353](../../src/anima/04-time-and-rules.md) | CU01 to CU03, DR08, DR09, TR02 |
| 7 | **An inhibit with reasons**: several parts can forbid the same thing, and the driver sees which one does | no rule found | DO04, TD06, BR04 |
| 8 | **Units**: jerk (m/s3), spring rate (N/m), damping (N*s/m), inertia (kg*m2), resistance (ohm), light (lm, cd, lx), humidity (g/m3), gradient, consumption (kWh/km, l/100 km). A result without a named unit cannot be the type of a field | [A1:91, A1:119](../../src/anima/01-types-and-objects.md) | TD03, RG03, RG05, EL03, CV04 |
| 9 | **Host functions for the line**: wire, section, points, signals, limits, platform side. Only the weather module is shown so far | [A3:219](../../src/anima/03-world.md) | CU, TK, TS |

Two rules follow from decisions that already exist and are not gaps: the engine solves networks and Anima holds no equations for them
([A4:383](../../src/anima/04-time-and-rules.md)), and data between control units travels as events and questions, not as a medium.

## 5. The ten most important points (proposal)

1. **A train as a thing**, with one leading cab, a command line to all vehicles and a rule for a vehicle that does not answer (TR03 to TR07).
2. **The hand-over to the physics** for torque, brake force, wheel speed and load (gap 2).
3. **Curves** for motors, retarder, resistance and sound (gap 3).
4. **The inhibit chain** of doors, brakes, ramp, charging plug and dead-man device (DO04, TD06).
5. **Doors with a release and a side**: release apart from opening, side from the travel direction, closed state over a whole train (DO02, TS01, TS02).
6. **One brake demand, several brakes**: friction, retarder or electric, stop brake, and for the tram the track brake and sand (BR01 to BR05, TB01 to TB06).
7. **The traction drive**: demand, limited change of effort, slip control, and electric braking into the line, a resistor or a store (TD01 to TD05, DR05, DR06).
8. **Current collection**: pantograph, live and dead sections, line breaker, and what stays alive without the line (CU01 to CU04, CU06).
9. **Dead-man device and emergency braking with levels and causes** (TO01, TB05).
10. **Points and tram signals as partners in a hand-shake** (TK02 to TK04, TK10).

Point 1 should come before the first tram part is written. If each tram part assumes a single vehicle, all of them change later.

## 6. Published figures

For plausibility, not as test values. All of them need a check against the document itself.

| Figure | Value | Evidence |
| :--- | :--- | :--- |
| Line voltage at 750 V nominal | 500 V lowest, 900 V highest permanent, 1000 V for a short time | [search], EN 50163 by title |
| Tram braking from 70 km/h | about 2.7 m/s2 and 69 m in emergency braking; about 1.1 m/s2 and 177 m with one brake failed | [search], BOStrab Annex 2, partly calculated from an incomplete table |
| Tram train in street traffic | at most 75 m long | [search], BOStrab section 55 |
| Low-floor tram | 6 x 100 kW, 70 km/h, 600 or 750 V, about 45 t empty | [search], M1 |
| City bus gearbox | 6 gears, 3.364 to 0.590, reverse 3.770, up to 2,000 Nm | [search], M4 |
| Battery bus | 125 kW continuous and 485 Nm for each motor, charging at 150 kW, about 490 kWh in a solo test vehicle | [search], M3 |
| Battery bus consumption and charging | about 1.2 kWh/km; depot 50 to 175 kW, on the route about 250 to 450 kW | [read], W8 |
| Stop brake | about 4 bar on the rear axle | [read], W3 |

## 7. Open questions for the owner

Each has a recommendation, so work can go on without an answer.

1. **Does "in Traktion" mean multiple traction?** Recommendation: yes. Both readings are in the list, and only the priority of systems TR and TS depends on it.
2. **Which trams are in scope first?** One or two directions, low floor or high floor (Stadtbahn), 600 or 750 V. Recommendation: a fictional low-floor
   articulated tram with two cabs at 750 V that can run as a double. It needs every hard part (two cabs, side release, train), and decision 0097 already
   chose a fictional vehicle for the first bus.
3. **Traction as physics or as declared values?** Recommendation: the pack declares curves and limits, and a library of the engine calculates forces and currents.
   This matches the decided rule for connections.
4. **How deep is the supply network?** (A) wire live or dead for each section, (B) plus a voltage that drops with load, (C) plus energy given back to other vehicles.
   Recommendation: A for the first tram, with the voltage as a value from the start so that B needs no change in packs.
5. **Which drive has the first bus?** Recommendation: diesel with an automatic gearbox first, because most existing descriptions are about it; the battery bus second.
   The Bus priority above includes both. With diesel first, DR05 to DR07 move to the second bus.
6. **How many vehicles can a train have, and can they couple during play?** Recommendation: no fixed limit in the language, coupling only when the train is created, coupling in service later.
7. **Which train protection?** None, a simple train stop, or a neutral supervised system. Recommendation: none for the first tram (running on sight), then a neutral train stop.
8. **Are trolleybus, third rail and running without a wire in scope?** The vision names trolleybuses (`docs/src/vision.md:65`), and M-0162 waits for an owner decision on trolleybus scope.
   Recommendation: later, but the supply design must allow two poles and a shoe.
9. **Are legal rules enforced or only reported?** For example the dead-man device or a door opened while moving. Recommendation: the vehicle does what the real one does; the rule itself is data for each country.
10. **How far do failures and driver assistance go?** Recommendation: each part can say that it is degraded or failed from the start; assistance systems come later.

## 8. Keys

### 8.1 Coverage keys

`KEY:n` means line `n` of this page.

| Key | Page |
| :--- | :--- |
| A1 | [anima/01-types-and-objects.md](../../src/anima/01-types-and-objects.md) |
| A2 | [anima/02-instances.md](../../src/anima/02-instances.md) |
| A3 | [anima/03-world.md](../../src/anima/03-world.md) |
| A4 | [anima/04-time-and-rules.md](../../src/anima/04-time-and-rules.md) |
| VF | [simulation/vehicle-functions.md](../../src/simulation/vehicle-functions.md) |
| VP | [simulation/vehicle_physics.md](../../src/simulation/vehicle_physics.md) |
| VD | [simulation/vehicle-dynamics.md](../../src/simulation/vehicle-dynamics.md) |
| RV | [simulation/rail-vehicles.md](../../src/simulation/rail-vehicles.md) |
| VC | [simulation/vehicle-controls.md](../../src/simulation/vehicle-controls.md) |
| FB | [simulation/fuel-battery.md](../../src/simulation/fuel-battery.md) |
| BD | [simulation/breakdowns.md](../../src/simulation/breakdowns.md) |
| PX | [simulation/passengers.md](../../src/simulation/passengers.md) |
| SG | [architecture/script-generator.md](../../src/architecture/script-generator.md) |
| SET | [reference/settings.md](../../src/reference/settings.md) |
| SLI | [formats/text/sli.md](../../src/formats/text/sli.md) |
| SCO | [formats/text/sco.md](../../src/formats/text/sco.md) |
| BUS | [formats/text/vehicles/bus.md](../../src/formats/text/vehicles/bus.md) |
| HOF | [formats/text/vehicles/hof.md](../../src/formats/text/vehicles/hof.md) |
| MOD | [formats/text/vehicles/model_cfg.md](../../src/formats/text/vehicles/model_cfg.md) |
| CAB | [formats/text/vehicles/passengercabin_cfg.md](../../src/formats/text/vehicles/passengercabin_cfg.md) |
| SND | [formats/text/vehicles/sound_cfg.md](../../src/formats/text/vehicles/sound_cfg.md) |
| VAR | [formats/text/vehicles/predefined-variables.md](../../src/formats/text/vehicles/predefined-variables.md) |
| TT | [formats/text/timetable.md](../../src/formats/text/timetable.md) |
| TP | [formats/text/ticketpacks.md](../../src/formats/text/ticketpacks.md) |
| MON | [formats/text/money.md](../../src/formats/text/money.md) |
| ZUG | [formats/text/zug.md](../../src/formats/text/zug.md) |
| QS | [quality/vehicle-systems-report.md](../../src/quality/vehicle-systems-report.md) |
| QA | [quality/air-pressure-report.md](../../src/quality/air-pressure-report.md) |
| PAN | [roadmap/phase-17/M-0162.md](../../src/roadmap/phase-17/M-0162.md) |
| CLI | [roadmap/phase-17/M-0163.md](../../src/roadmap/phase-17/M-0163.md) |
| REQ | [roadmap/phase-16/M-0153.md](../../src/roadmap/phase-16/M-0153.md) |

Seen while checking, and not changed here because the task excludes it:

- [vehicle-functions.md](../../src/simulation/vehicle-functions.md) line 161 says that nothing consumes the spring factor; [vehicle-systems-report.md](../../src/quality/vehicle-systems-report.md) line 13 says it was fixed on 2026-10-20.
- The same page, line 382, says that no overhead-line input exists, and [rail-vehicles.md](../../src/simulation/rail-vehicles.md) line 36 puts the supply off. [M-0162](../../src/roadmap/phase-17/M-0162.md) has had a first model since 2026-12-30.

### 8.2 Sources

| Key | Source | Evidence |
| :--- | :--- | :--- |
| B*nn* | BOStrab, section *nn* (B36 is section 36). [Official text](https://www.gesetze-im-internet.de/strabbo_1987/), not reachable from this session. B51 includes Annex 4 | [search] |
| R13, R46, R48, R79, R100, R107 | UN Regulations No. 13 (brakes), 46 (indirect vision), 48 (lighting), 79 (steering), 100 (electric drive), 107 (construction of buses) | R13, R100, R107 [search]; R46, R48, R79 by title, content [bg] |
| GSR | Regulation (EU) 2019/2144 on general safety, with UN Regulations 151 (blind spot) and 159 (moving off) | [search] |
| N1 | VDV 457, automatic passenger counting, by title | [bg] |
| N2 | EN 14750, air conditioning for urban and suburban rolling stock, by title (rail only) | [bg] |
| N3 | VDV 300 (IBIS) and [VDV 301 (IBIS-IP)](https://www.vdv.de/ip-kom-oev.aspx) | [search] |
| N4 | EN 50206-2, pantographs for metros and light rail vehicles, by title | [search] |
| N5 | EN 50163, supply voltages of traction systems, by title | [search] |
| N6 | EN 13452-1, mass transit brake systems, performance requirements, by title | [search] |
| N7 | EN 14752, bodyside entrance systems for rolling stock, by title | [search] |
| M1 | [Siemens Mobility, Avenio Nuremberg data sheet](https://assets.new.siemens.com/siemens/assets/api/uuid:45d8a104-487d-4efc-b364-d75be3aca5be/siemens-mobility-avenio-nuernberg-datenblatt-de-online.pdf) | [search] |
| M2 | [Mercedes-Benz Citaro, facts](https://www.mercedes-benz-bus.com/de/de/models/citaro/facts-citaro.pdf) | [search] |
| M3 | [Daimler Truck, eCitaro technical data](https://www.daimlertruck.com/en/newsroom/pressrelease/technical-data-for-mercedes-benz-ecitaro-with-nmc-3-batteries-52203319) | [search] |
| M4 | [ZF EcoLife](https://en.wikipedia.org/wiki/ZF_EcoLife) (encyclopedia article on the product) | [search] |
| L1 | [Energy recovery in DC light rail networks, arXiv 1808.05938](https://arxiv.org/pdf/1808.05938) | [search] |
| L2 | Running without a wire: [Guangzhou](https://www.railwaygazette.com/urban/2014/06/13/guangzhou-supercapacitor-tram-unveiled/), [topology and concept](https://www.globalrailwayreview.com/article/74270/catenary-free-operation-of-trams-topology-and-operational-concept), [Energies 14(9) 2411](https://mdpi.com/1996-1073/14/9/2411) | [search] |
| L3 | Requests to signals and points by loop, transponder or radio: trade articles on tram signalling (Rail Engineer on Manchester Metrolink) | [search] |
| W1 | Wikipedia, [Oberleitung](https://de.wikipedia.org/wiki/Oberleitung) | [read] |
| W2 | Wikipedia, [Kneeling](https://de.wikipedia.org/wiki/Kneeling) | [read] |
| W3 | Wikipedia, [Haltestellenbremse](https://de.wikipedia.org/wiki/Haltestellenbremse) | [read] |
| W4 | Wikipedia, [Stromabnehmer](https://de.wikipedia.org/wiki/Stromabnehmer) | [read] |
| W5 | Wikipedia, [Ground-level power supply](https://en.wikipedia.org/wiki/Ground-level_power_supply) | [read] |
| W6 | Wikipedia, [Mehrfachtraktion](https://de.wikipedia.org/wiki/Mehrfachtraktion) | [read] |
| W7 | Wikipedia, [Trolleybus](https://en.wikipedia.org/wiki/Trolleybus) | [read] |
| W8 | Wikipedia, [Battery electric bus](https://en.wikipedia.org/wiki/Battery_electric_bus) | [read] |
| W9 | Wikipedia, [Magnetschienenbremse](https://de.wikipedia.org/wiki/Magnetschienenbremse) | [read] |
| W10 | Wikipedia, [Zweirichtungsfahrzeug](https://de.wikipedia.org/wiki/Zweirichtungsfahrzeug) | [read] |
| W11 | Wikipedia, [Weiche (Bahn)](https://de.wikipedia.org/wiki/Weiche_(Bahn)) | [read] |
| W12 | Wikipedia, [Zugbeeinflussung](https://de.wikipedia.org/wiki/Zugbeeinflussung) | [read] |
| W13 | Wikipedia, [Sicherheitsfahrschaltung](https://de.wikipedia.org/wiki/Sicherheitsfahrschaltung) | [read] |
| BG | General knowledge of vehicles, no source read | [bg] |

## Owner answers

The owner answered questions 1 to 4 and 6 to 10 on 2027-01-02. Question 5 is answered too (2027-01-02, see
[decision 0101](../../decisions/0101-anima-bus-tram-scope-owner-answers-2027-01-02.md)): the first bus is a
diesel-electric hybrid with diesel and electric drive. The answers and their effect on
the priorities above are in [decision 0101](../../decisions/0101-anima-bus-tram-scope-owner-answers-2027-01-02.md). Answer 3 differs from the recommendation.
