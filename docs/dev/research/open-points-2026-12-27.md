# Offene Punkte vom 2026-12-27: OPTS-244 bis OPTS-250

| Feld | Wert |
| :--- | :--- |
| **Datum** | 2026-12-27 |
| **Zweck** | Entscheidungsvorlage. Nichts ist entschieden; der Owner entscheidet. |
| **Basis** | `origin/master` (`a26faa1e`) |

**Vorbemerkungen.** OPTS-244 bis OPTS-250 liegen nicht auf `origin/master`, sondern auf `agent/process-worktree-merge` (`2ca2dacb`). Ich habe sie von dort übernommen und die Statuszeile auf »research note …, owner decision open« gesetzt. Die CLAUDE.md-Kopie im Auftrag ist älter als `origin/master`; ich habe die Abschnitte 2, 4 und 11 aus `origin/master` gelesen.

## Übersicht

| Ticket | Entscheidung nötig | Empfehlung |
| :--- | :--- | :--- |
| OPTS-244 Skips in Tests unsichtbar | nein | Test-Skips im Summary nennen (Modul, Anzahl); Exit bleibt 0 |
| OPTS-245 Commit-Hook nicht installiert | ja | Hook nicht installieren; Regel in CLAUDE.md §4 und CONTRIBUTING streichen |
| OPTS-246 Owner-Sammelfragen | ja (4 Fragen) | Siehe Abschnitt; Antworten in den Einzeltickets festhalten |
| OPTS-247 Lock-Wrapper außerhalb des Repos | ja (Regeltext §4) | Wrapper nach `scripts/prflow/` holen, cwd-basiert |
| OPTS-248 Hauptcheckout bleibt zurück | ja | Prüfskript für Rückstand; Owner benennt, wer ff-merged |
| OPTS-249 OPTS-221-Status veraltet | nein | `11d04e13` ist in `master`; drei Stellen korrigieren |
| OPTS-250 Board-Drift | ja | Skript nach `scripts/`; Owner-Check-Status festlegen |

## OPTS-244: Summary zählt Skips nicht

**Fakten (gelesen, nicht ausgeführt).**
- `scripts/local_ci.py:165` ordnet jedem Modul nur einen Exit-Code zu: 0 pass, 77 SKIP, sonst FAIL. `summarize` (:174–183) zählt Module, nicht Tests.
- `scripts/ci/cilib.py:15, 87–90`: Code 77 kommt nur aus `ci.skip()`, also bei fehlendem Tool.
- Module mit Tests: `60-test.py:12` (`cargo test`; ignorierte Tests zählen nicht) und `30-script-tests.py:11–12` (jede `scripts/test_*.py` ist ein Schritt). Ein unittest-Skip liefert Exit 0; `OK (skipped=N)` steht nur im Modul-Log.
- Skip-Stellen: `test_blender_detect.py:20` (Klasse, 6 Tests, unter Windows), `test_linux_only.py:78, 85` (2 Tests), `test_asset_check.py:103` (1 Test, ohne `node`).
- `test_local_ci.py:101–105` prüft nur das Modul-Skip, nicht den Test-Skip.

**Optionen.**
- (a) `30-script-tests` liest `skipped=N` aus der Modulausgabe und nennt Datei und Anzahl im Summary. Exit bleibt 0. Aufwand: klein.
- (b) Skips abschaffen: Blender-Testattrappen für Windows bauen, Linux-Tests portieren. Aufwand: mittel, nicht sicher machbar.
- (c) Erwartungsliste erlaubter Skips; jeder andere Skip macht den Lauf rot. Aufwand: klein bis mittel.

**Empfehlung: (a) jetzt, (b) für Blender später.** CLAUDE.md §4 verlangt Nennung, nicht Fehlschlag. (a) setzt das um, ohne den Lauf zu blockieren.

**Owner-Frage:** Soll ein Test-Skip nur im Summary stehen (a), oder den Lauf rot machen, außer er steht auf einer Erlaubnisliste (c)?

**Erster Schritt ohne Entscheidung:** Testfall in `test_local_ci.py`, der ein Modul mit `skipped=1` erwartet und auf dem Elternstand fehlschlägt (BOARD DoD 10).

## OPTS-245: Commit-Hook nicht installiert

**Fakten.**
- `git config --get core.hooksPath` ist leer; `.git/hooks` enthält nur Beispiele.
- `scripts/install-hooks.sh:8` setzt `core.hooksPath` für alle Worktrees des Repos.
- `scripts/pre-commit:28–32`: Fehlt `cargo-seq.sh`, läuft `cargo` ohne Build-Lock. In dieser Sitzung findet `command -v cargo-seq.sh` nichts.
- Der Hook führt `fmt`, Clippy und Rustdoc aus (:79–84), also Builds bei jedem Commit.
- Widerspruch: CLAUDE.md:87 verbietet das Umgehen des Hooks, CONTRIBUTING.md:110 nennt ihn »opt-in«.
- `local_ci.py` deckt Clippy (`50`) und Rustdoc (`70`) ab; die Merge-Regel (CLAUDE.md §2) nutzt `local_ci`, nicht den Hook.

**Optionen.**
- (a) Hook installieren, vorher den Fallback ohne Lock (`pre-commit:28–32`) auf Abbruch umstellen. Aufwand: klein bis mittel; jeder Commit baut.
- (b) Hook aus den Regeln nehmen (CLAUDE.md:74, :87, CONTRIBUTING.md:110); die Datei bleibt als optionales Werkzeug. Aufwand: klein.
- (c) Hook installieren, aber nur Konfliktmarker und Format prüfen; Clippy und Rustdoc bleiben in `local_ci`. Aufwand: mittel.

**Empfehlung: (b).** Der Hook prüft, was `local_ci` vor dem Merge ohnehin prüft, und baut bei jedem Commit. Das passt nicht zu »keine vollen Gates mehr«.

**Owner-Frage:** Soll der Hook (a) installiert, (b) aus den Regeln gestrichen oder (c) auf Format und Konfliktmarker verkürzt werden?

**Erster Schritt ohne Entscheidung:** Den Fallback ohne Lock in `pre-commit` auf Abbruch umstellen. Das gilt für (a) und (c); bei (b) bleibt es eine offene Frage.

## OPTS-246: Owner-Sammelfragen

**Fakten.** Die vier Fragen stehen in `docs/dev/research/owner-questions-2026-12-27.md`. Geprüft habe ich:
- OPTS-182 nennt ADR 0071 als Entscheidung. OPTS-182 selbst (Zeilen 16, 23) sagt, dass ADR 0071 das Replay-Format ist (`docs/decisions/0071-replay-format.md`). Der Verweis ist falsch.
- OPTS-221: Die Statuszeile sagt »not merged«, `11d04e13` ist aber Vorfahre von `origin/master` (über Merge `201260ec`). Siehe OPTS-249.
- Nicht geprüft: die Zeilennummern im Owner-Dokument, die Zahl der Overlay-Kacheln, die Lizenz von `stats_alloc`.

**Optionen je Frage** (Empfehlungen aus dem Owner-Dokument übernommen):
1. Ganzzahl zu Gleitkomma: (a) Mischung behalten, (b) strikt mit `2.0`, (c) nur Literale. **Empfehlung (b).**
2. Host-Oberfläche Fahrzeug/Person: Slice-Namen jetzt festlegen; `nearest`/`position`-Typ wartet auf OPTS-223.
3. Allocator für Benches: (a) `stats_alloc` als Dev-Abhängigkeit, (b) Ausnahme im Testcode. **Empfehlung (a)**, nach Lizenzprüfung.
4. Overlay-Kacheln: erst die Zahl ermitteln, dann (a) Status quo oder (b) Basis-`MapTile` behalten.

**Owner-Frage:** Je Frage eine Antwort: 1 (a/b/c), 2 (Liste ja/nein), 3 (a/b), 4 (Zahl nennen, dann a/b/c).

**Erster Schritt ohne Entscheidung:** Den OPTS-182-Verweis auf ADR 0071 durch einen Verweis auf `standards.md` §2.10 ersetzen.

## OPTS-247: Lock-Wrapper außerhalb des Repos

**Fakten.**
- `cargo-seq.sh`, `seq-run.sh` und `cargo-lowmem.sh` liegen nicht im Repo (CLAUDE.md:64–69). Keines ist in dieser Sitzung im Pfad.
- Scratch-Wrapper `locked_cargo.py` (10 Zeilen) nutzt das Arbeitsverzeichnis und `scripts/prflow/lock.py`; die Lockdatei liegt im gemeinsamen Git-Verzeichnis. Er ruft `cargo` direkt, nicht `cargo-seq.sh`.
- `locked_gate.py` (11 Zeilen) startet `local_ci.py --all --os all --strict`, also das volle Gate, das der Owner abgeschafft hat.
- Ob `cargo-seq.sh` denselben Lock nutzt, ist nicht prüfbar (`gate-optimisation-2026-12-27.md:54, :83`).
- CLAUDE.md §4 nennt keinen Scratch-Pfad; §3 (CLAUDE.md:56) nennt ihn.

**Optionen.**
- (a) Wrapper nach `scripts/prflow/`, cwd-basiert; §4 bleibt beim Verweis auf `cargo-seq.sh`. Aufwand: klein.
- (b) Repo-Wrapper ersetzt `cargo-seq.sh` und `seq-run.sh`; §4 wird umgeschrieben. Aufwand: mittel; Regeltext.
- (c) Scratch-Lösung bleibt, Regel nennt den Scratch-Pfad. Aufwand: null; jeder Agent kopiert die Datei von Hand.

**Empfehlung: (b).** Es gibt dann nur einen Lock-Weg. Der Lock liegt im gemeinsamen Git-Verzeichnis und gilt daher für alle Worktrees.

**Owner-Frage:** Ersetzt der Repo-Wrapper `cargo-seq.sh` und `seq-run.sh` (b), oder kommt er nur daneben (a), oder bleibt alles beim Scratch-Pfad (c)?

**Erster Schritt ohne Entscheidung:** Test in `test_local_ci.py`: zwei Prozesse, derselbe Lock, der zweite wartet.

## OPTS-248: Hauptcheckout bleibt zurück

**Fakten.**
- CLAUDE.md §2 Schritt 4 verlangt `git push origin master`, nennt aber nicht, wer den Hauptcheckout fast-forwardet.
- Stand dieser Prüfung: Hauptcheckout (laut `git worktree list`) und `origin/master` zeigen beide auf `a26faa1e`. Der Rückstand ist also nicht dauerhaft.
- In dieser Sitzung hat die Sandbox Git-Befehle an den Hauptcheckout verweigert. Ein `ff-only` dort ist damit für Agenten nicht möglich.
- Pushes aus Worktrees aktualisieren `origin/master`, nicht die Arbeitskopie des Hauptcheckouts.

**Optionen.**
- (a) Agent versucht `ff-only`; bei Verweigerung meldet er es, und der Koordinator oder der Owner führt es aus. Aufwand: klein.
- (b) Prüfskript meldet, wenn der lokale `master` hinter `origin/master` liegt; der Koordinator ruft es nach jedem Merge auf. Aufwand: klein.
- (c) Der Owner ändert die Sandbox-Regel, sodass Agenten den Hauptcheckout fast-forwarden dürfen. Aufwand: null im Code.

**Empfehlung: (b) und (a).** Das Prüfskript ist ein reiner Lesebefehl.

**Owner-Frage:** Wer fast-forwardet den Hauptcheckout nach jedem Merge: der Koordinator (a), der Owner von Hand, oder darf der Agent es nach einer Änderung der Sandbox-Regel (c)?

**Erster Schritt ohne Entscheidung:** `scripts/check_main_sync.py` (nur lesen) mit Test.

## OPTS-249: OPTS-221-Status veraltet

**Fakten.**
- `docs/dev/issues/OPTS-221-…md:7` sagt »not merged«.
- `docs/dev/BOARD.md:194` sagt »not yet merged«.
- `11d04e13` ist Vorfahre von `origin/master` (`merge-base --is-ancestor`, über `201260ec`, 2026-12-27).
- `owner-questions-2026-12-27.md:9` ist bereits richtig.
- In `iss221-checker-handback.md` habe ich die Zeichenkette »not merged« nicht gefunden. Das Owner-Dokument sagt etwas anderes; ich habe die Datei nicht vollständig gelesen.

**Optionen.** (a) Nur die Ticketzeile korrigieren. (b) Ticket, Board und Hand-back in einem Commit korrigieren, mit `11d04e13` und `201260ec`. Aufwand beider: klein.

**Empfehlung: (b).** Keine Entscheidung nötig; es ist eine Tatsachenkorrektur.

**Erster Schritt:** (b) in einem Commit.

## OPTS-250: Board-Drift

**Fakten.** Das Skript `scratchpad/iss_board_diff.py` (33 Zeilen) liest nur. Ich habe es in diesem Worktree ausgeführt: 18 MISMATCH, 6 OTHER, 99 NOBOARD. Das Ticket nennt 30; die Abweichung ist nicht geklärt.
- Bestätigt: OPTS-014 (Datei »done«, Board `[~]` in den Zeilen 119, 166, 251), OPTS-018 (243), OPTS-183 (442), OPTS-188 (436).
- OPTS-124 und OPTS-151 erscheinen nicht als Mismatch.
- Das Skript nimmt nur die erste ISS-Nummer jeder Zeile und liest die Board-Zeilen 92 bis 735 fest.

**Optionen.**
- (a) Skript nach `scripts/` mit Test; Datei-Status auf »in« setzen, solange der Owner-Check fehlt. Aufwand: klein.
- (b) Board an die Dateien anpassen; »done« gilt mit dem Commit. Aufwand: klein; widerspricht den Owner-Check-Zeilen.

**Empfehlung: (a).** Owner-Check-Zeilen bleiben `[~]`, bis der Owner sie erfasst.

**Owner-Frage:** Gilt eine Datei erst nach dem Owner-Check als »done« (dann bis dahin »in«), oder schon mit dem Commit?

**Erster Schritt ohne Entscheidung:** Skript nach `scripts/` übernehmen, nur lesend, mit Test.
