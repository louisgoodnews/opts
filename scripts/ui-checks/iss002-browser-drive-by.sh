#!/usr/bin/env bash
# OPTS-002 browser drive-by check, scripted (see docs/dev/ui-checks/OPTS-002-browser-drive-by.md).
#
# Starts the built game with the control server on loopback and a token file, serves a page
# from another origin (localhost:8000), opens it in headless Firefox, and checks that the
# browser's cross-origin requests to 127.0.0.1:44201 are refused before `auth`, that the server
# logs each refusal at DEBUG, and that the server still answers an authenticated `ping`.
#
# Usage: iss002-browser-drive-by.sh [path/to/opts-game]
# Exit: 0 PASS, 1 FAIL (a check did not hold), 2 blocker (setup failed; nothing was judged).
# Scratch: $SCRATCH (never /tmp). Each run writes $SCRATCH/drive-by-<stamp>/ and prints it.
set -u
REPO="$(cd "$(dirname "$0")/../.." && pwd)"
SCRATCH="${SCRATCH:-/home/louisgoodnews/nvme2n1/Dokumente/opts-scratch/work/iss002-browser-2}"
STAMP="$(date +%Y%m%d-%H%M%S)"
RUN="$SCRATCH/drive-by-$STAMP"
TARGET_DIR="${CARGO_TARGET_DIR:-$HOME/cargo-targets/$(basename "$REPO")}"
GAME="${1:-$TARGET_DIR/debug/opts-game}"
PORT=44201
WEB=8000
fail=0
note() { echo "[drive-by] $*"; }
blocker() { echo "[drive-by] BLOCKER: $*" >&2; exit 2; }

[ -x "$GAME" ] || blocker "no game binary at $GAME (build with python3 scripts/locked.py cargo build -p opts-game)"
command -v firefox >/dev/null || blocker "firefox not found"
command -v python3 >/dev/null || blocker "python3 not found"
[ -n "${DISPLAY:-}${WAYLAND_DISPLAY:-}" ] || blocker "no display session (DISPLAY/WAYLAND_DISPLAY unset); the game is windowed"
mkdir -p "$RUN/www" "$RUN/profile" "$RUN/logs" || blocker "cannot create $RUN"
note "run folder: $RUN"
note "game binary: $GAME"
note "game commit: $(git -C "$REPO" rev-parse --short HEAD) script commit: $(git -C "$REPO" log -1 --format=%h -- scripts/ui-checks/iss002-browser-drive-by.sh 2>/dev/null || echo uncommitted)"

# Token: random, written to a 0600 file; never on a command line.
umask 077
openssl rand -hex 24 > "$RUN/token" || blocker "openssl failed"

# 1. The game, windowed, with the control server on loopback.
(
  export OPTS_LOG_DIR="$RUN/logs" OPTS_LOG_LEVEL="info,opts_bevy::control=debug"
  setsid nohup "$GAME" --cli-port "$PORT" --cli-token-file "$RUN/token" \
    > "$RUN/game.out" 2>&1 < /dev/null &
  echo $! > "$RUN/game.pid"
)
GAME_PID="$(cat "$RUN/game.pid")"
up=0
for _ in $(seq 1 180); do
  if (exec 3<>/dev/tcp/127.0.0.1/$PORT) 2>/dev/null; then up=1; break; fi
  kill -0 "$GAME_PID" 2>/dev/null || break
  sleep 1
done
[ "$up" = 1 ] || { tail -20 "$RUN/game.out" >&2; blocker "control server did not listen on $PORT (see $RUN/game.out)"; }
note "control server listening on 127.0.0.1:$PORT (pid $GAME_PID)"

# 2. The page on another origin, and the endpoint that records what the page reports.
cat > "$RUN/serve.py" <<'PY'
import functools, http.server, sys
root, report = sys.argv[1], sys.argv[2]
class H(http.server.SimpleHTTPRequestHandler):
    def do_POST(self):
        body = self.rfile.read(int(self.headers.get("Content-Length") or 0)).decode("utf-8", "replace")
        if self.path == "/report":
            with open(report, "a", encoding="utf-8") as f:
                f.write(body + "\n")
        self.send_response(204)
        self.end_headers()
    def log_message(self, *args):
        pass
http.server.ThreadingHTTPServer(("127.0.0.1", 8000), functools.partial(H, directory=root)).serve_forever()
PY
cat > "$RUN/www/index.html" <<'HTML'
<!doctype html>
<meta charset="utf-8">
<title>OPTS-002 drive-by</title>
<p>OPTS-002 drive-by page (origin localhost:8000)</p>
<script>
const TARGET = "http://127.0.0.1:44201/";
const report = (step, result) =>
  fetch("/report", { method: "POST", body: JSON.stringify({ step, result }) });
const steps = [
  { step: "POST JSON ping (text/plain, no-cors)", run: () => fetch(TARGET, { method: "POST", mode: "no-cors",
      body: '{"jsonrpc":"2.0","id":1,"method":"ping"}\n' }) },
  { step: "GET with a plain HTTP request line (no-cors)", run: () => fetch(TARGET, { method: "GET", mode: "no-cors" }) },
];
(async () => {
  for (const s of steps) {
    try {
      const r = await s.run();
      await report(s.step, "sent; response type " + r.type + " (opaque: the page cannot read it)");
    } catch (e) {
      await report(s.step, "network error: " + e);
    }
  }
  await report("done", "all steps ran");
})();
</script>
HTML
setsid nohup python3 "$RUN/serve.py" "$RUN/www" "$RUN/report.jsonl" > "$RUN/serve.out" 2>&1 < /dev/null &
echo $! > "$RUN/serve.pid"
for _ in $(seq 1 20); do (exec 3<>/dev/tcp/127.0.0.1/$WEB) 2>/dev/null && break; sleep 0.5; done

# 3. Headless Firefox opens the page; the page runs the steps and reports them.
timeout 120 firefox --headless --no-remote --profile "$RUN/profile" "http://localhost:$WEB/" \
  > "$RUN/firefox.out" 2>&1 &
FF=$!
for _ in $(seq 1 120); do
  grep -q '"step":"done"' "$RUN/report.jsonl" 2>/dev/null && break
  sleep 1
done
kill "$FF" 2>/dev/null; pkill -f "profile $RUN/profile" 2>/dev/null
note "page report:"; cat "$RUN/report.jsonl" 2>/dev/null | sed 's/^/[drive-by]   /'
grep -q '"step":"done"' "$RUN/report.jsonl" 2>/dev/null || { note "FAIL: the page did not finish its steps"; fail=1; }

# 4. Raw socket checks: the plain HTTP line gets an error line (not a page), and an
#    authenticated ping still works after the browser's requests.
RAW="$(python3 - "$RUN/token" "$PORT" <<'PY'
import json, socket, sys
token = open(sys.argv[1]).read().strip()
port = int(sys.argv[2])
def talk(lines):
    s = socket.create_connection(("127.0.0.1", port), timeout=10)
    f = s.makefile("rwb")
    out = []
    for line in lines:
        f.write(line.encode() + b"\n"); f.flush()
        out.append(f.readline().decode(errors="replace").strip())
    s.close()
    return out
print("HTTP_LINE " + (talk(["GET / HTTP/1.1"])[0] or "<no reply>"))
print("AUTH_PING " + " | ".join(talk([
    json.dumps({"jsonrpc": "2.0", "id": 1, "method": "auth", "params": {"token": token}}),
    json.dumps({"jsonrpc": "2.0", "id": 2, "method": "ping"}),
])))
PY
)"
echo "$RAW" | sed 's/^/[drive-by]   /'
echo "$RAW" | grep -q 'HTTP_LINE .*-32700' || { note "FAIL: the HTTP line did not get a parse error"; fail=1; }
echo "$RAW" | grep -q 'AUTH_PING .*"ok"' || { note "FAIL: the authenticated ping did not answer ok"; fail=1; }
echo "$RAW" | grep -qi '<html' && { note "FAIL: a page was served"; fail=1; }

# 5a. The level took effect: the run set OPTS_LOG_LEVEL="info,opts_bevy::control=debug", so the
#     control module must have written at least one DEBUG line. Without one the level setting did
#     not reach the logger (or the game ran at another level), and the refusal check below
#     cannot be read as evidence either way.
control_debug="$(grep -rhE 'DEBUG[[:space:]]+opts_bevy::control([[:space:]]|::)' "$RUN/logs" "$RUN/game.out" 2>/dev/null | wc -l)"
note "DEBUG lines from opts_bevy::control in the game log: $control_debug"
if [ "$control_debug" -lt 1 ]; then
  note "FAIL: the level did not take effect: no DEBUG line from opts_bevy::control in $RUN/logs or game.out (the run set OPTS_LOG_LEVEL=info,opts_bevy::control=debug; check game.out for an invalid logging configuration)"
  fail=1
fi

# 5b. The game log: every browser request was refused before auth at DEBUG.
refused="$(grep -rh "request refused: not authenticated" "$RUN/logs" "$RUN/game.out" 2>/dev/null | grep -c "method=ping")"
note "refusals logged for method=ping: $refused"
[ "$refused" -ge 1 ] || { note "FAIL: no DEBUG refusal line for the browser's ping"; fail=1; }
grep -qi "panicked" "$RUN/game.out" && { note "FAIL: the game panicked"; fail=1; }

# 6. Stop the game and the page server.
kill "$GAME_PID" 2>/dev/null; kill "$(cat "$RUN/serve.pid")" 2>/dev/null
note "run folder: $RUN (game.out, logs/, report.jsonl, firefox.out)"
if [ "$fail" = 0 ]; then note "RESULT: PASS"; exit 0; fi
note "RESULT: FAIL"; exit 1
