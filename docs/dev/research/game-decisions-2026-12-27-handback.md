# Hand-back: decisions on owner-blocked game tickets (2026-12-27)

Branch `agent/decide-game-tickets-2026-12-27`, from `origin/master` (`b31dc1d8`). Docs only: no Rust, no build, no game run. Source: [decision-memos-2026-12-27.md](decision-memos-2026-12-27.md). The decisions were taken by the decision agent under the owner's delegation of 2026-12-27.

## Per ticket

| Ticket | Record | Decision | Left open |
| :--- | :--- | :--- | :--- |
| OPTS-044 collision | [0078](../../decisions/0078-iss044-collision-first-step-scope.md) | First step: contact events with `coll_energy` and the chain-push test in M-0171. Pedestrians, `[crashmode_pole]`, sound, protected meshes, head yaw out. Collisions page "Not yet" list updated. | The chain test is not written or run (needs a build). |
| OPTS-045 TrackIR | [0079](../../decisions/0079-iss045-trackir-via-opentrack-udp.md) | In scope through an opentrack UDP receiver in M-0166; no native SDK in the first version. Parity matrix row updated. | opentrack packet layout and licence check before the build. |
| OPTS-047 career | [0080](../../decisions/0080-iss047-career-first-slice-money-after-m0156.md) | In scope; first slice is money only, on the M-0156 cash-desk model, after M-0156. Vision line unchanged. | Owner sets costs and fare. |
| OPTS-049 input devices | [0081](../../decisions/0081-iss049-gamepad-wheel-in-m0035-desk-after-iss045.md) | Gamepad, wheel and analogue axes in M-0035 (M-0142 status already agrees). Desk in M-0168 after OPTS-045, through the action registry. | Wheel test; hidapi licence review; M-0035 to name the axes. |
| OPTS-051 sharing | [0082](../../decisions/0082-iss051-manual-sharing-with-static-index.md) | First version: manual files plus a static git index; nothing hosted. mod.io and Workshop deferred. | M-0031 page is not in `docs/src/roadmap/phase-6/` (its sharing section cannot be written yet); Workshop answer; hosting is an owner question. |
| OPTS-052 component swaps | [0083](../../decisions/0083-iss052-component-swaps-stay-in-m0169.md) | Stays in M-0169, approved by the owner on 2026-11-25 (M-0135 scope note; M-0135 not extended). M-0169 status, ROADMAP line and phase page corrected to "approved, not started". | Printer part checked against M-0156 and OPTS-053. Deviates from the memo's option A (see the record). |
| OPTS-054 emergency vehicles | [0084](../../decisions/0084-iss054-roaming-services-from-group-lists-no-global-cfg-switch.md) | Groups from the map lists and density; no switch in `global.cfg`. Format page addendum added. Siren priority stays in M-0049 Phase E. | One-map game check; service kind of the group `Emergency` (owner; TODO in code). |
| OPTS-143 glass facade | [0085](../../decisions/0085-iss143-one-facade-near-the-route.md) | One facade near the bus route, captured with and without AO; facade picked in the game run. | The capture and the owner's look (story 3.2). |
| OPTS-194 tempomat | [0086](../../decisions/0086-iss194-tempomat-from-20-kmh-on-key-k.md) | Hold from 20 km/h; cancel by brake, throttle, second press or neutral; no downhill braking. Key `K`; `t` stays with the `ticket` action. | HUD, saving, check of OMSI `keyboard.cfg` for `K`. |
| OPTS-195 lane keeping | [0087](../../decisions/0087-iss195-lane-hint-centre-line-player-only.md) | Hint only, no steering; reference is the centre line of the `[path]` spline; player bus only; from 20 km/h; key `I`. | Lane width check (the `[path]` width is parsed but not read); threshold and acceptance criteria. |
| OPTS-196 greeting | [0088](../../decisions/0088-iss196-greeting-distance-is-spatial.md) | "Distance" is spatial: reference 1 m, maximum 41 m. | Game run (date, map); voice-file licence (owner). |
| OPTS-145 epic | none | Decision deferred: waits for the editor (M-0051, not started). Scope unchanged. | Everything; the status row says so. |
| OPTS-184 traffic index | none | Decision deferred: crate or module re-check after the bench of M-0196. Scope unchanged. | Everything; the status row says so. |

Owner-only items left open and not decided here: permanent deletion of data (none in these tickets), changes to the vision (none made), changes to CLAUDE.md rules (none made), the owner's costs and fare (OPTS-047), the hosting question and Workshop answer (OPTS-051), the licence questions (OPTS-196, OPTS-049).

## Deviations from the memo

- OPTS-052: the memo recommended putting component swaps into M-0135. The owner's scope note of 2026-11-25 already keeps them in M-0169, so that decision was followed (0083).
- OPTS-194: the memo's cancel list has no throttle; the owner's draft acceptance has it. Throttle added (0086).
- OPTS-049: the memo asked to align M-0142's status line. It already says that gamepad and wheel are M-0035's, so no edit was made to M-0142.

## Commits

- `3f83623a` docs(decision): decide owner-blocked game tickets, records 0078 to 0088
- `9c42c661` docs(decision): fix collision decision link and M-0169 status marker
- `7cc9b8ac` docs(decision): roadmap line for M-0169 matches the approval
- the commit that adds this file (see `git log` on master)

## Check result

`python scripts/local_ci.py --only 10-hygiene,20-docs,25-structure,30-script-tests` on `3f83623a`: 10-hygiene pass, 25-structure pass, 30-script-tests pass (35 + 13 + 11 tests, OK), 20-docs FAIL on two broken relative links and the roadmap audit. Both were fixed in `9c42c661` and `7cc9b8ac`: the collision link path, and the M-0169 status marker and ROADMAP line (roadmap audit: 22 findings, 22 explained, as before). The run on the final head is listed in the final report of the agent. Not run: none of the four modules was skipped.

## Main checkout

Updated by a fast-forward merge of the agent branch into `master` and `git push origin master`, if the steps in the final report say so. See the final report for the result.
