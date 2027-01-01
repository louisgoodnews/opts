# OPTS-002 browser drive-by check, 2026-12-01

**Result: FAIL** (check 5 of the script: no DEBUG refusal line for the browser's `ping`). The other checks held.

## Setup

- Game: `opts-game` built from `7ba67fa0` (debug, windowed), `--cli-port 44201`, token file, under the rustrim `game.lock` (`flock`, released after the run).
- Page: `http://localhost:8000/` served from a scratch folder, a different origin from the control port.
- Browser: `/usr/bin/firefox --headless` (decision 0021). Version not recorded by the script.
- Script: `scripts/ui-checks/iss002-browser-drive-by.sh`, run detached; log `opts-scratch/work/iss002-browser-2/drive-by-run.log`, run folder `opts-scratch/work/iss002-browser-2/drive-by-20261201-212219/`.

## Results

| Check | Result |
| :--- | :--- |
| Page ran both steps (no-cors POST JSON `ping`; GET) | held: both requests completed, responses opaque to the page |
| Raw `GET / HTTP/1.1` line gets an error line, not a page | held: `-32700 parse error` |
| Authenticated `auth` then `ping` still answers | held: `{"ok":true}`, then `{"pong":true}` |
| No HTML served | held |
| DEBUG line `request refused: not authenticated`, `method=ping`, from the browser | **not held: 0 lines** in `logs/` and `game.out` |

## Why check 5 did not hold

The refusal log is written in `crates/opts-bevy/src/control/server/auth.rs` (`gate`), and it needs a parsed request with a `method`. The browser's request starts with an HTTP request line and headers. The server's line reader parses the first line (`POST / HTTP/1.1`), which is not JSON, so the request fails at parse with no method and never reaches `gate`. That matches the raw-line result above. This is an inference from the code and the logs; it was not traced through the server.

So the requirement as written ("each refusal logged at DEBUG, with `method=ping`") is not met for the browser case. Either the server should log parse failures from non-JSON lines at DEBUG, or the check's expectation needs to change. That decision is for the owner. The script was not changed to make it pass.

## Correction

The 2026-11-24 entries on `BOARD.md` (line 165 and the log at line 926) and the issue file say the browser check passed and cite this file. This file did not exist on `master` when checked on 2026-12-01, and today's run failed. Those PASS claims are withdrawn. OPTS-002 stays open.

## Next step

Owner decision: whether a non-JSON request line is logged at DEBUG (and with what method value), or whether the check is changed to expect a parse-error log line. Then rerun the script under the game lock.
