# Player-hosted sessions without an OPTS server (OPTS-046)

| Metadata | Value |
| :--- | :--- |
| **Issue** | [OPTS-046](../../planning/issues/gaps/OPTS-046-multiplayer-co-op-dispatch.md) |
| **Date** | 2027-01-02 |
| **Owner direction** | 2027-01-02: multiplayer is not an explicit goal of the game; OPTS has no server |
| **Scope** | Desk research. No build, no game run, no network test. |
| **Status** | Research. Every recommendation here is a **proposal**. |

Evidence tags: **[repo]** read in the repository; **[read]** page or registry entry read on 2027-01-02;
**[search]** search-result summary only, the page itself was not opened; **[est]** own estimate, not measured;
**[bg]** general knowledge, not checked.

Several hosts (Steamworks, Cloudflare, Tailscale, iroh docs, RFC Editor, Gaffer on Games) could not be
reached from the research session, so their points are **[search]** and must be rechecked before anyone
builds on them.

## 1. Question

How can players use their own computers to host an OPTS session that other players join, with no server
run by the project?

## 2. Recommendation (proposal)

Use a **listen server**: the host's game is the only simulation and guests receive state. Connect by
**direct IP** first (forwarded port, IPv6, or a virtual network the players set up themselves). The least
risky first version is **host drives, one guest watches as a read-only dispatcher**. Do not build lockstep.
Do not choose a crate before the experiment in section 7.

## 3. What OPTS gives and does not give today

[repo]

- Fixed step, 64 Hz by default; seeded random numbers; fixed reduction order
  ([determinism page](../../src/architecture/determinism-replays.md) §1 to §3,
  [ADR 0070](../../decisions/0070-determinism-rules.md), binding for all simulation crates).
- Bit equality is required only for the same build on the **same machine**. Identity across platforms is
  not claimed (page §7).
- The bit-equality test covers the traffic step only. Vehicle simulation and articulation are not covered
  (page §9). [ADR 0071](../../decisions/0071-replay-format.md) (replay format) also covers traffic only.
- [Articulation physics](../../src/architecture/articulation-physics.md) records (P3) pitch and roll
  computed per rendered frame rather than per fixed step. Whether this still holds was not rechecked.
- Earlier research: [gameplay scope note](iss046-050-gameplay-scope-2026-12-23.md), section 4.
- [Crate architecture](../../crates/architecture.md) (G5) and [catalog](../../crates/catalog.md)
  (`opts-net`) name "lockstep multiplayer". Neither was decided, and this report advises against it.

## 4. Hosting models

"Peer-to-peer with a relay" describes how packets travel and who owns which state. A relay can also
carry a listen server, so the relay question is separate (section 5).

### 4.1 Comparison

| | A. Listen server (proposed) | B. Peer-to-peer, each peer owns its bus, relay if needed | C. Lockstep (inputs only) |
| :--- | :--- | :--- | :--- |
| Who simulates | Host only | Each peer its own bus; one peer owns traffic, passengers, clock | Every machine simulates everything |
| Timetable run | Host sends changes | Bus owner sends its run; clock owner sends time | Recomputed on each machine |
| Vehicle poses | Host sends all | Each owner sends its own | Recomputed from inputs |
| Boarding | Host sends counts and events | Needs a single owner per stop, else two buses board the same people | Recomputed |
| Traffic | Host sends positions | Traffic owner sends positions | Recomputed |
| Bandwidth per guest [est] | about 10 to 400 kbit/s (4.2) | similar to A | about 10 kbit/s |
| Determinism needed | none | none | bit identity across machines, **not claimed** |
| Main risk | Guest's own actions are delayed by one round trip; host upload grows with guests | Two owners disagree on shared things (collisions, stops, traffic reacting to a remote bus) | Silent desync |
| Host leaves | Session ends | Ownership must move (extra work) | Others can continue in principle |

**What breaks under lockstep** [repo]: cross-machine identity is not claimed (§7); vehicle physics uses
`f32` and has no bit-equality test; vehicle input is sampled in `Update` with the frame delta
(ADR 0071, context); any order that depends on a machine's loading speed would also have to be removed.
Lockstep also waits for the slowest player [search:
[Gaffer, deterministic lockstep](https://gafferongames.com/post/deterministic_lockstep/)].

**What breaks under A and B**: no determinism claim is involved, because each piece of state has one
simulating machine. A guest must not run its own traffic or passengers, and must not feed received or
interpolated values into a simulation (the same rule as page §1 for display values).

Model A also fits the guest-drives case later in two ways: the host simulates the guest's bus from the
guest's inputs (felt delay), or the guest simulates its own bus and sends the pose (the model B rule for
that one bus; cheating is no concern in co-op). The second is the likely choice, and is not decided here.

### 4.2 Bandwidth estimate

[est] Payload only, no protocol overhead. Traffic count 200 is an assumption; no general AI cap was
found (scheduled AI is capped at 24, `crates/opts-world-load/src/traffic/scheduled.rs:30`).

| State | Source in code [repo] | Estimate |
| :--- | :--- | :--- |
| Clock, weather, season | session state | below 0.1 kB/s |
| Timetable run (stop index, delay) | `crates/opts-bevy/src/route/state.rs` | below 0.1 kB/s, on change |
| One bus: pose, speed, doors, lights | `crates/opts-session-vehicles/src/types.rs`, script variables | 64 to 128 bytes at 20 Hz: 1.3 to 2.6 kB/s |
| Boarding counts and events | `crates/opts-sim-passengers` | below 1 kB/s |
| AI traffic, 200 agents, 24 bytes each at 10 Hz | `crates/opts-traffic/src/agent.rs` | about 48 kB/s |
| Individual walking passengers | not proposed | not estimated |

A read-only dispatcher needs the first four rows and a coarse traffic picture or none: about
**2 to 5 kB/s**. A second driver who sees traffic needs about **50 kB/s (400 kbit/s)**, less if only
nearby agents are sent. Model C sends inputs only: about 16 bytes at 64 Hz, 1 kB/s.

### 4.3 Content on each machine

Every player needs the same map and vehicles installed. The host sends names, versions and checksums,
**never asset files or scripts**. This follows the
[vision](../../src/vision.md) ("we do not ship copyrighted content") and
[ADR-0002](../../src/adr/0002-clean-room-policy.md). The design uses OPTS's own state model; no OMSI or
LOTUS code, protocol or content is used. A mismatch check is needed before joining.

## 5. NAT traversal without our own server

| Option | What it needs | Cost | Licence of the Rust part | Limits |
| :--- | :--- | :--- | :--- | :--- |
| Direct IP, manual port forward | Host configures the router; guest types the address | free | none | Fails behind carrier-grade NAT unless the provider helps [search: [CGNAT study](https://arxiv.org/pdf/2311.04658.pdf); bg] |
| Direct IPv6 | Both have IPv6; host firewall allows the port | free | none | Availability differs by provider [bg] |
| Automatic mapping (UPnP; PCP/NAT-PMP) | Router has it switched on | free | [igd-next](https://crates.io/crates/igd-next) 0.18.0 MIT; [crab_nat](https://crates.io/crates/crab_nat) 0.8.2 MIT [read] | Often off; no help behind carrier-grade NAT [bg] |
| Player-run virtual network (Tailscale, ZeroTier, similar) | Each player installs it; OPTS uses direct IP | free personal tiers; Tailscale: 6 users, non-commercial [search: [pricing](https://tailscale.com/pricing)] | no code in OPTS | Third-party account and terms; player's choice |
| STUN only (hole punching) | A public STUN server **and** a way to swap addresses (a code pasted in chat) | free; e.g. Google's, with no service promise [search: [glossary](https://bloggeek.me/webrtcglossary/stun/)] | e.g. [str0m](https://crates.io/crates/str0m) MIT OR Apache-2.0 [read] | Fails with symmetric NAT [search: [RFC 3489](https://www.rfc-editor.org/rfc/rfc3489.txt)] |
| matchbox (WebRTC) | A signalling server; the project names no public one | would need hosting | MIT OR Apache-2.0 [read: [README](https://github.com/johanhelsing/matchbox)] | Conflicts with "no server"; Bevy 0.19 |
| iroh with n0's public relays | Nothing of ours; addresses swapped as a ticket | free, rate-limited, meant for development and hobby use [search: [relays](https://docs.iroh.computer/iroh-services/relays/public)] | [iroh](https://crates.io/crates/iroh) 1.7.0 MIT OR Apache-2.0 [read] | Third party can change terms; no ready Bevy replication path was checked |
| Cloudflare TURN | An account and secret credentials | 1,000 GB a month free, then paid [search: [pricing](https://developers.cloudflare.com/realtime/pricing/)] | not checked | A secret cannot ship in a free, open-source game: **not usable** |
| Steam Datagram Relay | Steamworks partner, own app, proprietary SDK | 100 USD per app [search: [fee](https://partner.steamgames.com/doc/gettingstarted/appfee), [relay](https://partner.steamgames.com/doc/features/multiplayer/steamdatagramrelay)] | [steamworks](https://crates.io/crates/steamworks) 0.13.1 MIT / Apache-2.0 [read]; SDK itself is not | Ties the game to Steam: **not proposed** (`opts-steam` only finds installations) |

No free option without a relay works for every pair of players. The plain statement to users would be:
"direct connection; if it fails, use a virtual network". iroh is the candidate if that proves too hard.

### 5.1 Bevy networking crates

Versions, licences and requirements from crates.io [read]; OPTS uses Bevy 0.20
([Cargo.toml](../../../Cargo.toml)). None was built against OPTS.

| Crate | Version | Licence | Bevy | Note |
| :--- | :--- | :--- | :--- | :--- |
| [bevy_replicon](https://crates.io/crates/bevy_replicon) | 0.45.11 | MIT OR Apache-2.0 | 0.20 | State replication; listen server named in the [README](https://github.com/simgine/bevy_replicon); transport via an adapter |
| [bevy_replicon_renet](https://crates.io/crates/bevy_replicon_renet) / [_quinnet](https://crates.io/crates/bevy_replicon_quinnet) | 0.21.1 / 0.23.0 | MIT OR Apache-2.0 | 0.20 | The adapters |
| [lightyear](https://crates.io/crates/lightyear) | 0.31.0 | MIT OR Apache-2.0 | 0.20, Rust 1.97.1 | Replication, prediction, host-client mode ([README](https://github.com/cBournhonesque/lightyear)) |
| [bevy_renet](https://crates.io/crates/bevy_renet) | 6.0.0 | MIT OR Apache-2.0 | 0.20 | Transport only |
| [bevy_quinnet](https://crates.io/crates/bevy_quinnet) | 0.24.0 | MIT OR Apache-2.0 | 0.20 | Transport only (QUIC) |
| [bevy_matchbox](https://crates.io/crates/bevy_matchbox) | 0.15.0 | MIT OR Apache-2.0 | 0.19 | Does not match |

Proposed first candidate: **bevy_replicon with the renet adapter**; lightyear is the alternative if
client prediction is needed for a second driver. This is a judgement from the descriptions, not a test.

## 6. Roles for a first version

| Order | Roles | Why |
| :--- | :--- | :--- |
| 1 (proposed) | Host: driver. Guest: read-only dispatcher (timetable run, delay, bus position on a map, boarding counts) | Only modelled state, small bandwidth, no guest 3D world, no guest physics |
| 2 | Add: guest rides as an observer in the 3D world | Needs pose interpolation and traffic |
| 3 | Add: guest drives a second session vehicle | Needs vehicle ownership, collisions, stop sharing |
| not planned | Dispatcher instructions (hold, reroute), stop requests, radio | Not modelled today |

The host is always a player; no headless host is needed. There is no dispatcher screen today, so role 1
needs one new view. Whether role 1 is fun enough to be worth building is an owner question (section 9).

## 7. Cheapest experiment

**E1, two local processes** (proposed, not run). A throwaway program, outside the game: a host steps an
`opts-traffic` world with 200 agents plus one scripted bus pose at 64 Hz and replicates it with
bevy_replicon and the renet adapter; a client process receives. Delay of 100 ms and 2 % loss are added
(`tc netem` on loopback needs root; otherwise a conditioner in the program). Run 10 minutes.

Pass only if all hold:

1. no disconnect and no panic;
2. after the host stops, every agent and the bus on the client match the host within the send precision;
3. mean payload plus overhead is at most 80 kB/s;
4. the age of the newest state on the client is at most 300 ms for 99 % of samples.

Fail on 3: send only nearby agents and rerun. Fail on 1, 2 or 4: try lightyear with the same rule.

E1 settles the model A stack and its bandwidth. It does **not** test NAT: that needs **E2**, two
households trying direct IP, then a virtual network, before any promise to players. Lockstep cannot be
settled on one machine, since one machine is all the rules claim; if the owner ever wants it, the first
check is the traffic state hash compared between two different computers.

## 8. Limits of this report

No code was run. Crate behaviour comes from descriptions and READMEs. Relay, Steam, Cloudflare and
virtual-network terms are search summaries and change often. Bandwidth figures are arithmetic.
Security (a host accepts input from strangers: message size limits, no file transfer, a join code) was
not studied and must be part of any design.

## 9. Open questions for the owner

1. Is the proposed first version (host drives, guest dispatches, read-only) worth having, or is a second
   driver the only version that interests you?
2. Is "direct IP, otherwise set up a virtual network yourself" acceptable for players?
3. Would a third party's free public relay (iroh) be acceptable, knowing it can be limited or withdrawn?
4. Should the "lockstep" wording in the crate architecture and catalog pages be corrected?
5. Should E1 get a ticket, or stay unscheduled?

## Vision change for the owner to apply

In `docs/src/vision.md`, section "A Game", replace

> - Multiplayer (long-term) with dispatcher/driver roles.

with

> - Multiplayer is not an explicit goal. OPTS runs no server; a session hosted on a player's own computer
>   may be explored later, with low priority (owner decision 2027-01-02).
