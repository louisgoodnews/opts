# Open on-screen checks: triage, 2026-12-08

The roadmap lists 27 open visual checks (checkboxes that ask for a screenshot, a visual comparison or an in-game look). This page sorts them. "Protocol" means the check can be driven through the control protocol on loopback (`--cli-port`); "person" means the result is a judgement of the picture or of the feel, which only a person can sign off.

Done this session (evidence in `docs/dev/ui-checks/`):

| Item | Check | Result |
| :--- | :--- | :--- |
| M-0084 | Jump to entry point lands the camera and the vehicle | Done, `2026-12-08-camera-jump.md`; sign-off open with the project lead |
| M-0123 | Fuel gauge and low-level indicator on the HUD | Low-reserve warning seen at 5 % ("LOW RESERVE" in text); sign-off open |
| M-0045 | Indicator, door and steering-wheel animation on the MAN SD200 | Not judged: the HUD shows no indicator state and the dashboard is out of frame in the captures |

## Protocol-driven, not yet run

| Item | What it needs | Notes |
| :--- | :--- | :--- |
| M-0049 | Lane changes on a multi-lane road; junction with signals on three maps | `traffic.dump` and `traffic.set_density` exist; choose a multi-lane spot and capture |
| M-0050 | Signals at crossings; pedestrians hold at a crossing | Captures from a fixed camera position and `sim.set_time` |
| M-0055 | Vehicle presets (city bus, articulated bus, tram) load in the game | `config.load`, then `snapshot`; one run per preset |
| M-0046 | Three maps render unchanged | A `snapshot` per map against a reference set |
| M-0048 | A/B screenshots and frame times on Ruhrau V2 | `visual-ab.sh` exists; the reference must be agreed first |

## Needs a person's judgement

| Item | Why a person |
| :--- | :--- |
| M-0079 | Visual spot-check of vehicles with unreliable vertices (MAN NG272 cockpit) |
| M-0060, M-0122 | Tonemapping and colour are judged against a reference scene chosen by the project lead |
| M-0091 | Shadow settings: assessment of cascades and bias |
| M-0117 | Braking and exhaust on dry, wet and snow: feel and look |
| M-0138, M-0104 | Screenshot recipes and visual confirmation of meshes |
| M-0137 | In-game editor interaction feel |
| M-0176 (OPTS-141, 142, 143) | Glass on traffic, trains and scenery |
| M-0053 | Sign of the articulation alpha by comparison with OMSI itself (needs someone with OMSI running) |
| M-0124 | Passenger load: the debug panel does not exist; the check needs a way to see the mass first |

## Not a screenshot check

M-0025, M-0103 and M-0081 carry visual lines, but their open items are code or research, not a look at the screen.

## Next step

Run the protocol group first (M-0049, M-0050, M-0055, M-0046), one item per run, and record each under `docs/dev/ui-checks/` with its screenshots kept outside the repository. The person group needs the project lead; the list above is the request.
