# Topic: SDK kits and Blender

Source: `sdk/kits/`, `sdk/blender_detect.py`, `sdk/blender_range.json`, strategy 206 sections 4.3
and 9. Blender is never bundled.

## Find Blender

- `sdk/blender_detect.py` finds a user-installed Blender. The path comes from the environment
  variable `OPTS_BLENDER` or an explicit argument.
- It reads the version and checks it against the range in `sdk/blender_range.json`. The range
  is a first guess until real installs confirm it.
- The version is recorded in every export's manifest.

## Bench kit (first slice)

- `sdk/kits/bench.py` checks a spec file in metres, Y up. Run it without Blender:
  `python3 sdk/kits/bench.py --spec <job>/spec.json`.
- Export runs inside Blender's Python, in background mode with factory settings:
  `blender -b --factory-startup --python sdk/kits/bench.py -- --spec <job>/spec.json --out <job>/out/bench.glb`
- Exit codes: 0 ok, 1 spec invalid, 2 unreadable file or bad usage, 3 export needs Blender,
  4 export fails rule V2 or V3.

## Job folder

- One new folder per run. It holds `spec.json`, `out/` and the log.
- Nothing is written outside it. Output files are checked before they leave the folder.

## Tests without Blender

The unit tests use fake executables and fixtures. No test may need Blender to be installed.
