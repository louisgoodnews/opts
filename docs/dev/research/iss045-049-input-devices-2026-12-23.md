# OPTS-045 and OPTS-049: head tracking, gamepad, wheel and driver's desk input

| Metadata | Value |
| :--- | :--- |
| **Issue(s)** | [OPTS-045](../../planning/issues/gaps/OPTS-045-trackir-head-tracking.md) (TrackIR head tracking); [OPTS-049](../../planning/issues/tasks/OPTS-049-gamepad-wheel-and-desk-input.md) (gamepad, wheel, driver's desk). Related: OPTS-073 (force feedback) |
| **Cards** | [M-0166](../../src/roadmap/phase-18/M-0166.md), [M-0168](../../src/roadmap/phase-18/M-0168.md), [M-0035](../../src/roadmap/phase-7/M-0035.md), [M-0142](../../src/roadmap/phase-7/M-0142.md); [input devices](../../src/reference/input-devices.md); [ADR-0006](../../src/adr/0006-control-protocol.md) |
| **Date** | 2026-12-23 |
| **Base commit** | `99709fa0` |
| **Scope** | Desk research: repository and public sources. No build, no game run, no OMSI installation. |
| **Status** | Research; proposals need the owner's decision |

Tags: [K] code fact (file:line opened at this commit); 🌐 public literature; 📚 community fact; ❓ unverified or from general knowledge. Source reading is in the [Sources](#sources) table.

## 1. Summary

| Question | Answer | Confidence | Evidence section |
| :--- | :--- | :--- | :--- |
| Q1. Head-pose interfaces | TrackIR SDK access terms were not retrieved. Its interface is proprietary and, in practice, Windows-only. The only route that can cover Linux, Windows and macOS is a UDP receiver fed by a vendor-neutral tool such as opentrack. The opentrack UDP layout is **not confirmed** from a source I could read. | Medium (coverage); low (layout) | §2 |
| Q2. Bevy 0.20 gamepads | Bevy 0.20.0 gets gamepads from gilrs 0.11.2 (through bevy_gilrs). Axes, buttons, hotplug and rumble are present. A wheel's pedals arrive as axes, but unmapped axis codes come through as numbers. Rumble is strong and weak motors only, on Linux and Windows; macOS and the default backend do nothing. The candidate crates' licences pass `deny.toml`; hidapi's bundled C library has a GPL-3 option (a review item, §4.3). | High (versions, code); medium (wheel behaviour, untested) | §3 |
| Q3. Driver's desk hardware | Community builds mostly use a USB HID joystick (often an ATmega32U4 board). Serial and MIDI were not found. The registry is keyboard-only. The control protocol can carry analogue values (`drive.set`), but it is not a device interface. | Medium | §4 |
| Q4. Analogue axes today | Yes, for pad axes: throttle, brake and steering are read from a gamepad (dead zone 0.05). They are settings text rows with no capture UI. The keyboard path ramps pedals and steering. OPTS-049's "not rebindable" statement is stale. | High | §5 |
| Q5. Force feedback | gilrs and Bevy offer rumble only (two motors). Constant-force and spring effects exist in the Linux kernel API and in SDL3's haptic API, but no crate in the tree exposes them. Their platform coverage is open. | High (gilrs); medium (SDL3) | §6 |
| Proposed design | One device-input layer with a source per device kind (head pose, axes, buttons), each with a test source. Device buttons map to registry action ids, not to `KeyCode`. | Proposed | §7 |

## 2. Q1: head-pose interfaces (OPTS-045, M-0166)

### 2.1 TrackIR SDK

- 📚/❓ Access and licence terms: **not retrieved.** The NaturalPoint and OptiTrack pages were blocked from this session (see S13). A search snippet says the SDK has separate licence terms and that access is by request form (S9). Treat as unverified.
- 🌐 The article describes the proprietary TrackIR interface as "only intended for use with TrackIR products", and says its data stream was encrypted from 2008 for some titles, with a "citation needed" tag (fetched, S1). Treat the encryption claim as weak.
- [K] The code already says the device is a Windows DLL that a Linux build cannot load: `crates/opts-bevy/src/head_track/device.rs:38-41` (TODO comment). This is the repository's own statement, not a tested fact.
- ❓ Platform: Windows only. A search snippet (S12) reports that NaturalPoint does not support Linux; forum posts (snippet) describe Wine and Linuxtrack workarounds. Not checked against vendor text.

### 2.2 Vendor-neutral route: opentrack UDP

- [K/🌐] The opentrack README (fetched, S6) says the codebase runs on Windows and GNU/Linux, with macOS "currently unmaintained" (`README.md`, line 21). It lists "Relaying via UDP" as an input (line 35), and UDP relay and virtual joystick as outputs (lines 54-55). The README's tracker list does not name TrackIR (case-insensitive search: no hit).
- 🌐 Licence, per the README (S6, line 104): "Almost all code is licensed under the ISC license … There is no copyleft code." This is the README's own statement; the licence files were not read.
- ❓ UDP packet layout: **not confirmed.** Snippets (S10) say a packet is 48 bytes, six little-endian doubles, read as x, y, z, yaw, pitch, roll. A second snippet describes a different FreePIE packet (3 floats, 12 bytes). The opentrack wiki, which would document the format, was not reachable (403 from the session). Treat the layout as a hypothesis.
- [K] The receiver shape already exists: the `HeadPoseSource` trait with `poll()` returning `Result<Option<HeadPose>, HeadPoseError>` (`crates/opts-bevy/src/head_track/device.rs:14-21`). A UDP source needs only `std::net::UdpSocket`, so it adds no crate. ❓ The send rate and port are not documented here.

### 2.3 Which route covers three platforms

| Route | Linux | Windows | macOS | Licence and access | Status |
| :--- | :--- | :--- | :--- | :--- | :--- |
| TrackIR SDK (native) | ❓ no (snippet S12) | ❓ yes ([K] device.rs:38-41) | ❓ no | Unknown; not retrieved | Open |
| opentrack → UDP → OPTS receiver | Sender and receiver run (S6 line 21) | Yes (S6) | Receiver only; sender unmaintained (S6) | ISC for opentrack code (S6, line 104); the receiver is OPTS code | Layout open |
| Linuxtrack, Wine glue | ❓ snippet only | — | — | ❓ | Not evaluated further |

**Proposed:** the UDP receiver is the only route that covers all three systems on the OPTS side. The player runs the sender on the computer that has the camera. The owner decides whether a native TrackIR backend is also wanted (Windows only; needs the SDK terms).

## 3. Q2: Bevy 0.20 gamepads and wheels (OPTS-049, M-0035)

### 3.1 Versions and the library in use

| Item | Version | Evidence |
| :--- | :--- | :--- |
| bevy | 0.20.0 | `Cargo.lock:642-644`; workspace `Cargo.toml:293` (default features on) |
| bevy_internal depends on bevy_gilrs | — | `Cargo.lock:1344` (inside `bevy_internal`) |
| bevy_gilrs | 0.20.0 | `Cargo.lock:1137-1139` |
| gilrs | 0.11.2 | `Cargo.lock:3507-3508` |
| gilrs-core | 0.6.8 | `Cargo.lock:3520-3521` |

[K] So gamepad input in this build is gilrs, through Bevy. Bevy's gamepad types are in `bevy_input` (`gamepad.rs`).

### 3.2 What Bevy and gilrs give

- [K] Axes: `GamepadAxis` has `LeftStickX` through `RightZ`, plus `Other(u32)` (`bevy_input-0.20.0/src/gamepad.rs:675-693`, from the crate source). An unknown gilrs axis becomes `Other(code)` (`bevy_gilrs-0.20.0/src/converter.rs:28-36`).
- [K] Buttons: an unknown button becomes `GamepadButton::Other(code)` (`converter.rs:3-24`).
- [K] Hotplug and the SDL mapping database are listed in the gilrs README (`gilrs-0.11.2/README.md`, feature list, S8).
- [K] Linux evdev table: gilrs-core knows the axes `ABS_X` to `ABS_RZ` and the hat axes (`gilrs-core-0.6.8/src/platform/linux/gamepad.rs:1195-1206`). The wheel and pedal codes (`ABS_WHEEL`, `ABS_GAS`, `ABS_BRAKE`) are not in that table, and a search of gilrs and gilrs-core finds none of those names. So a wheel's pedals and steering arrive as raw codes unless an SDL mapping maps them. ❓ Not tested on a wheel.
- ❓ Windows: gilrs defaults to the `wgi` feature (gilrs `Cargo.toml` features, S8). The `xinput` feature is off by default, and bevy_gilrs does not turn it on.

### 3.3 Steering wheels and pedals

- [K] A wheel is a gamepad to gilrs. OPTS maps pad axes to throttle, brake and steering (`crates/opts-bevy/src/gamepad_input/bindings.rs:15-20`). See §5.
- Limits: the mapping depends on the driver. The code's own TODO says the dead zone is a guess and that a wheel may need a wider one (`crates/opts-bevy/src/gamepad_input/systems.rs:13-14`). No wheel has been read on hardware.

### 3.4 Alternatives

| Library | Version checked | Licence (crate Cargo.toml) | Platforms | Notes |
| :--- | :--- | :--- | :--- | :--- |
| gilrs (in use) | 0.11.2 | Apache-2.0/MIT (S8) | Linux evdev, Windows WGI and XInput, macOS IOKit, wasm ([K] gilrs-core `platform/`) | Rumble only, through Bevy |
| bevy_gilrs | 0.20.0 | MIT OR Apache-2.0 (S8) | Via gilrs | Part of Bevy |
| bevy_input | 0.20.0 | MIT OR Apache-2.0 (S8) | Platform-neutral types | Part of Bevy |
| sdl3 (Rust binding) | 0.23.0 (last index entry) | MIT (S8) | Via SDL3 | Binds SDL3, including haptics and rumble |
| sdl3-sys | `0.8.0-pre-0+SDL-3.5.2-preview` | Zlib (S8) | Via SDL3 | Pre-release version string; maturity risk |
| sdl2 | 0.38.1 | MIT (S8) | Via SDL2 | Older generation |
| hidapi (Rust binding) | 2.6.7 | MIT (`hidapi-2.6.7/Cargo.toml:63`, S7) | Cargo features name Linux hidraw and illumos libusb (`Cargo.toml:72-82`) | Raw HID; licence review item in §4.3 |

`deny.toml` allow list: MIT, Apache-2.0, Zlib, BSD-2/3 and ISC are allowed (`deny.toml:24-40`). So gilrs, bevy_gilrs, bevy_input, sdl3, sdl3-sys, sdl2 and hidapi pass on their crate metadata. `deny.toml` does not check native libraries that a crate links (for example libudev or the SDL C library). ❓ SDL's own licence is zlib (general knowledge; the SDL headers were read, S4, but SDL's licence file was not).

### 3.5 Rumble in Bevy 0.20

- [K] Bevy exposes `GamepadRumbleRequest` with `Add` (duration, intensity) and `Stop`, and `GamepadRumbleIntensity` with strong and weak motors (`bevy_input-0.20.0/src/gamepad.rs:1689-1811`). The doc says the request does nothing if the gamepad or platform does not support rumble (`gamepad.rs:1757`).
- [K] bevy_gilrs builds gilrs `BaseEffect` values of kind `Strong` and `Weak` only (`bevy_gilrs-0.20.0/src/rumble.rs:10`, `:61`, `:73`). gilrs's doc says base effects follow the XInput model, with two motors (`gilrs-0.11.2/src/ff/base_effect.rs:14-15`, S8).

## 4. Q3: driver's desk hardware and OPTS's input paths

### 4.1 What hardware builders use

| Route | Evidence | Status |
| :--- | :--- | :--- |
| USB HID joystick from an ATmega32U4 board (Leonardo, Micro, Pro Micro) | 📚 Arduino blog and GitHub projects (snippets, S11): switches and levers sent as a simulated joystick. A Circuit Cellar note (snippet) says these boards have native USB and can present as HID | Common |
| Dedicated HID cab controller with a vendor driver | 📚 PI Engineering RailDriver (snippet, S11): a HID device with its own driver, which does not show as a standard game controller | Common, commercial |
| Keystrokes via a helper tool (JoyToKey) | 📚 Dovetail forum (snippet, S11) | Workaround |
| UDP packets | 📚 A forum reply (snippet, S11) says one simulator accepts UDP from custom hardware | Some simulators |
| Serial, MIDI | Not found in two searches | Open |

🌐 HID is the device class for keyboards, mice, game controllers and steering wheels; the USB HID specification is the common reference (fetched, S3).

### 4.2 Can the existing paths take desk input?

- [K] **Action registry (keyboard only).** `ActionKeys::just_pressed` and `pressed` read `ButtonInput<KeyCode>` (`crates/opts-bevy/src/action_keys.rs:97-110`). A desk button would need to become a `KeyCode`, or the registry needs a device-neutral button type. This is the main design decision (§7).
- [K] **Registry actions are ids, not keys.** Each action has a group, an id, a default chord and a scope (`crates/opts-bevy/src/action_keys/catalog.rs:6-17`). The gamepad bindings already name actions by id (`PAD_SETTINGS`, `bindings.rs:15-20`), so desk bindings could follow the same pattern.
- [K] **Control protocol.** `drive.set` takes `throttle` and `brake` (0..1), `steer` (-1..1), gear and parking brake, with an optional hold (`docs/src/architecture/control-protocol.md:228`). `input.key` and `input.key_hold` inject keys (lines 110-112). A bridge process could send desk values to OPTS over loopback JSON-RPC. That is possible, but it is a prototype path: it is opt-in (`--cli-port`), needs a token, and ADR-0006 is still "Proposed" (`docs/src/adr/0006-control-protocol.md:6`). The ADR also still names Bevy 0.14 (line 21).
- [K] **One path for analogue values.** `drive.set` values go into `RemoteControls`, which the keyboard system merges under the same gates (`crates/opts-bevy/src/vehicle_remote.rs:1-16`; `control-protocol.md:238-240`). Desk analogue values should use this same path.

### 4.3 Licence review item: hidapi

- [K] The Rust crate is MIT (`hidapi-2.6.7/Cargo.toml:63`). Its bundled C library, `etc/hidapi/LICENSE.txt:1-4`, says HIDAPI "can be used under one of three licenses": GPL-3.0, a BSD-style licence, or the original HIDAPI licence. The choice is the user's.
- [K] The crate's `build.rs` header says the file is under the GNU GPL v3 "or any later version" (`build.rs:6-8`). `deny.toml` checks crate metadata only, so it passes this crate. Whether the GPL header is acceptable is an owner or licence-review decision. I read only the header.

## 5. Q4: analogue axes today (OPTS-049 work item 1)

- [K] **Gamepad analogue axes exist.** `PAD_SETTINGS` (`crates/opts-bevy/src/gamepad_input/bindings.rs:15-20`): throttle on `RightZ`, brake on `LeftZ`, steering on `LeftStickX`, parking brake on the `West` button. The code marks the defaults as guesses (`bindings.rs:12-14`).
- [K] **Read each frame.** `pad_driving_system` (`crates/opts-bevy/src/gamepad_input/systems.rs:35-80`) turns an axis past its dead zone into pedal or steering values, and overrides the keyboard and mouse on that axis. The dead zone is 0.05 (`systems.rs:15`).
- [K] **Wired into the vehicle.** `crates/opts-bevy/src/vehicle_sim/plugin.rs:37-41` runs the pad systems after the keyboard and mouse systems, under the same run conditions.
- [K] **Settings rows.** The pad rows are `controls.pad.<id>` text settings (`crates/opts-game/src/action_settings/pad.rs:19-30`), synced into `PadBindings` (`pad.rs:39`). They can be changed by editing the text (for example through `settings.set`), but no capture screen exists, and the input-devices page says gamepad button rebinding is not in the Settings screen yet (`docs/src/reference/input-devices.md`, "Not done").
- [K] **Keyboard pedals and steering** ramp at fixed rates (`crates/opts-bevy/src/vehicle_sim/input.rs:85-120`). They are not analogue.
- [K] **Remote analogue holds.** `drive.set` values are held per axis (`vehicle_remote.rs`, `Hold` struct).
- [K] **Mouse driving** also writes pedal and steering values (`vehicle_sim/plugin.rs:33-36`, `mouse_driving_axes`).
- [K] **Rail vehicles** have no pedals or steering, so pad axes are skipped for them (`gamepad_input/systems.rs`, `Without<RailControls>` filter in `pad_driving_system`).

So OPTS-049's statement that the analogue axes "are not rebindable" is stale: they are read, and their settings exist. What is missing is a capture UI, a wheel tested on hardware, and a decision on the dead zone and gain.

## 6. Q5: force feedback

- [K] OPTS has a force-feedback path but no device backend. `crates/opts-game/src/force_feedback.rs` reads the script outputs `FF_Vib_Amp` and `FF_Vib_Period` and hands them to a `ForceFeedbackDevice`; the default device, `NoForceFeedback`, drops them (commit `4f9ed6a7`, 2026-11-30; plugin registered at `crates/opts-game/src/plugin.rs:83`). Its module comment leaves the backend and the amplitude scale to the owner. No crate in `crates/` uses gamepad rumble, hidapi, SDL, MIDI or serial.
- 🌐 The Linux kernel input API lists `FF_CONSTANT`, `FF_SPRING`, `FF_DAMPER`, `FF_RUMBLE` and periodic effects (fetched, S5).
- [K] gilrs-core's Linux backend uses only `FF_RUMBLE` (`gilrs-core-0.6.8/src/platform/linux/ff.rs:26-27`, `:56-57`). Windows WGI (`windows_wgi/ff.rs:22-33`) and XInput (`windows_xinput/ff.rs:23`) set the two motors. The macOS and default backends are no-ops (`platform/macos/ff.rs:16`; `platform/default/ff.rs:16`).
- [K] So gilrs gives rumble on Linux and Windows and nothing on macOS. It gives no constant or spring effect.
- 🌐 SDL3 defines `SDL_HAPTIC_CONSTANT` and `SDL_HAPTIC_SPRING` as haptic feature flags (`SDL_haptic.h:192`, `:270`, fetched, S4). Its header names Linux FF and Windows XInput as backends (`SDL_haptic.h:135`). SDL's simple rumble, `SDL_RumbleGamepad`, takes low and high motor strength (0 to 0xFFFF) and a duration in ms (`SDL_gamepad.h:1616-1628`). I did not find a platform matrix for constant or spring effects; macOS support is ❓.
- ❓ Windows DirectInput constant-force support was not checked. No Rust crate in the tree offers it.
- OPTS-073 links here. It asks the owner to decide force-feedback scope. Proposed split: rumble first (Bevy `GamepadRumbleRequest`, Linux and Windows), and constant and spring as a separate decision with a platform test.

## 7. Proposed shared device-input design (M-0166 and M-0168)

Status: **proposed**, not decided. Placement must be checked against the crate table in CONTRIBUTING.md, which I did not read in this session.

1. **One source trait per device kind.** Head pose already has one: `HeadPoseSource` (`head_track/device.rs:14-21`). Add the same shape for axes and buttons (pad, wheel, desk). Each source reports values; systems map them to vehicle inputs or to actions.
2. **Test source first.** A scripted source implements each trait. M-0166 criterion 3 and M-0168 criterion 2 both need one. None exists: no test implements `HeadPoseSource` (search of `crates/` finds none), and `gamepad_input` has no test that feeds a `Gamepad`.
3. **Head-tracking backend.** A UDP receiver on `127.0.0.1` implements `HeadPoseSource` with `std::net::UdpSocket` (no new crate). It should not be written until the packet layout is confirmed (§2.2). The native TrackIR backend waits for the owner's decision on SDK terms.
4. **Desk buttons map to registry action ids.** This needs the registry to accept device-neutral button ids, not only `KeyCode` (`action_keys.rs:97-110`). Desk analogue values go through the same path as `drive.set` (`vehicle_remote.rs`), so the gates and conflict rules apply.
5. **Rumble** as a `ForceFeedbackDevice` backend over Bevy `GamepadRumbleRequest`, after the owner decides OPTS-073's scope. The mapping from amplitude and period to two motors is open. Constant and spring effects wait for a platform test.
6. **Gamepad and wheel** remain M-0035's (M-0142 line 7 says so).

## 8. Still open

| Question | Who or what can settle it | Exact next step |
| :--- | :--- | :--- |
| TrackIR SDK licence, access and platforms | Owner; NaturalPoint's SDK terms (not reachable from this session) | Allow the NaturalPoint host in the session, or have the owner read the terms and record them in the parity-matrix row |
| opentrack UDP packet layout (order, units, byte order, rate) | Public opentrack wiki, or a capture from a real sender | Fetch the opentrack wiki UDP page (blocked here, 403). Record the layout in this note, then decide on the receiver |
| opentrack licence (the README says ISC; not checked further) | Owner or licence review | Check the licence files and headers of any part OPTS would touch; do not read GPL implementation code |
| Wheel axis codes (pedals, steering) on Linux and Windows | A real wheel and its driver | Connect the wheel, run the input-devices check, and log the axis names (`debug!` in `pad_driving_system`) |
| Rumble on macOS | gilrs or Bevy issue trackers; a macOS test | Check the gilrs issue list; test on a macOS machine |
| SDL3 constant and spring support per platform | SDL3 documentation or a platform test with `SDL_GetHapticFeatures` | Fetch the SDL haptic wiki page (blocked here) |
| Desk hardware: serial and MIDI | Desk builders' documentation | Narrower search, or ask the owner which desk is the target |
| hidapi GPL header in `build.rs` | Licence review | Owner or legal review of the `build.rs` header and of the C library's licence choice |
| Dead zone and gain for pedals and wheel | Owner; a wheel test | Decide after a wheel reading (the code marks both as guesses) |
| Whether the desk should use the control protocol or a registry device path | Owner | Decide between a registry device path and a loopback bridge |

## 9. Follow-ups for other files

| File | Line or claim | Problem | Proposed fix |
| :--- | :--- | :--- | :--- |
| [OPTS-045](../../planning/issues/gaps/OPTS-045-trackir-head-tracking.md) | "OPTS has no head-tracking code or documentation" | Stale. `crates/opts-bevy/src/head_track/` exists (`head_track/mod.rs:20-36`), the cockpit camera uses it (`camera/mode/vehicle_views/update.rs:23-45`), a setting exists (`crates/opts-game/src/head_track_settings.rs:13-15`), and it is documented (`docs/src/reference/settings.md:67-68`). The code came in with `448b2799` (2026-11-25), which is on master; its commit body says it was not built at that time. | Update the problem statement; record that the backend is a no-op and untested on hardware |
| [OPTS-045](../../planning/issues/gaps/OPTS-045-trackir-head-tracking.md) | Search of `crates/` and `docs/src/` finds hits only in the research report | Stale (see above) | Same |
| [M-0166](../../src/roadmap/phase-18/M-0166.md) | Objective says "OPTS has no head-tracking code" | Stale | Milestone owner to update |
| [OPTS-049](../../planning/issues/tasks/OPTS-049-gamepad-wheel-and-desk-input.md) | "The analogue axes for throttle and steering are not rebindable" | Partly stale: pad axis rows exist (`action_settings/pad.rs:19-30`); no capture UI | Reword |
| [OPTS-049](../../planning/issues/tasks/OPTS-049-gamepad-wheel-and-desk-input.md) | "M-0142's status line says gamepad and wheel rebinding is still open" | Already fixed: M-0142 line 7 says the gamepad and wheel are M-0035's | Remove the contradiction from the Problem section |
| [input-devices.md](../../src/reference/input-devices.md) | Gamepad rebinding "not in the Settings screen yet" | Accurate, but the page does not mention the `controls.pad.*` pedal and steering rows | Add a line on them |
| [ADR-0006](../../src/adr/0006-control-protocol.md) | "Bevy 0.14" (line 21) | Stale: the workspace is on Bevy 0.20 | ADR owner |

## Sources

| ID | Title | URL | How read | Accessed 2026-12-23 |
| :--- | :--- | :--- | :--- | :--- |
| S1 | TrackIR (Wikipedia) | https://en.wikipedia.org/wiki/TrackIR | fetched (page HTML, tags stripped) | 2026-12-23 |
| S2 | Force feedback (Wikipedia) | https://en.wikipedia.org/wiki/Force_feedback | fetched (page HTML, tags stripped) | 2026-12-23 |
| S3 | Human interface device (Wikipedia) | https://en.wikipedia.org/wiki/Human_interface_device | fetched (page HTML, tags stripped) | 2026-12-23 |
| S4 | SDL3 headers `SDL_haptic.h`, `SDL_gamepad.h` | https://raw.githubusercontent.com/libsdl-org/SDL/main/include/SDL3/SDL_haptic.h (and `SDL_gamepad.h`) | fetched (raw file; branch `main`, not pinned) | 2026-12-23 |
| S5 | Linux kernel input force-feedback docs (`ff.rst`) | https://raw.githubusercontent.com/torvalds/linux/master/Documentation/input/ff.rst | fetched (raw file) | 2026-12-23 |
| S6 | opentrack README | https://raw.githubusercontent.com/opentrack/opentrack/master/README.md | fetched (raw README; no source read) | 2026-12-23 |
| S7 | hidapi-rs crate 2.6.7 (licence files, `build.rs` header, Cargo.toml) | https://static.crates.io/crates/hidapi/hidapi-2.6.7.crate | fetched (tarball read; not built) | 2026-12-23 |
| S8 | Crate tarballs: gilrs 0.11.2, gilrs-core 0.6.8, bevy_gilrs 0.20.0, bevy_input 0.20.0, bevy_internal 0.20.0, sdl3 0.23.0, sdl3-sys (pre-release), sdl2 0.38.1, libudev-sys 0.1.4 | https://static.crates.io/crates/NAME/NAME-VERSION.crate (versions from https://index.crates.io/) | fetched (tarballs read; not built) | 2026-12-23 |
| S9 | Search: NaturalPoint TrackIR SDK licence | (search results only) | snippet | 2026-12-23 |
| S10 | Search: opentrack UDP packet layout (community pages) | (search results only; includes a mintlify.com page and a gist) | snippet | 2026-12-23 |
| S11 | Search: driver's desk builders (Arduino, Raildriver, forum threads) | (search results only; github.com/VaeluxV/Arduino-Train-Controller, piengineering.com, forums.dovetailgames.com) | snippet | 2026-12-23 |
| S12 | Search: TrackIR on Linux | (search results only; Linuxtrack AUR page, forum threads) | snippet | 2026-12-23 |
| S13 | Blocked hosts | naturalpoint.com, optitrack.com, forums.naturalpoint.com, wiki.libsdl.org, docs.rs, mintlify.com, github.com wiki | refused or unresolved by the session proxy; not retried | 2026-12-23 |
