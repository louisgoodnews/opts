# Offene Owner-Fragen: OPTS-221, OPTS-223, OPTS-240, OPTS-243

| Feld | Wert |
| :--- | :--- |
| **Datum** | 2026-12-27 |
| **Zweck** | Entscheidungsvorlage. Nichts ist entschieden; der Owner entscheidet. |
| **Basis** | `origin/master` (Checker-Commit `11d04e13` ist Vorfahre von `master`) |

Hinweis zu OPTS-221: Das Ticket sagt »not merged«. Das ist überholt: `11d04e13` ist über `201260ec` in `master` enthalten. Das Hand-back ([iss221-checker-handback.md](iss221-checker-handback.md)) sagt ebenfalls »not merged« und sollte korrigiert werden.

---

## Frage 1: `int` → `float` in Arithmetik und Vergleich (OPTS-221)

**Fakten**

- Widening ist implementiert: `ops.rs:103` (`number_result`, Mischung ergibt `float`), `ops.rs:72` (Vergleich über Zahlen), `ops.rs:84` (Division), `ty.rs:58` (`accepts`: `Float` nimmt `Int` an, auch bei `let` und Zuweisung).
- Auslöser ist `tests/fixtures/good/vehicle_limit.script:8`: `-(1.5 - 2) * 3 / 4`. Der Test `check_fixtures.rs:54` prüft diesen Fall.
- Dagegen steht die Designregel `docs/dev/research/opts-scripting/216-language-design.md:39`: »No implicit conversion between `int`, `float`, `bool` and text.« Die Dokumentation `docs/src/scripting/checker.md:49-50` erlaubt die Ausnahme.
- Für ein Float-Stack der VM spricht `216-language-design.md:132` (F1). Ein Widening ist dort also kein Hindernis.

**Optionen**

- **(a) Widening behalten (Status quo).** Kosten: Die Regel 216 #1 wird geändert, Doku `checker.md` bleibt. Der Code ist schon fertig. Nachteil: Ein Tippfehler wie `2` statt `2.0` fällt nicht auf.
- **(b) Strikt: keine Mischung.** Die Fixture schreibt `2.0`. Kosten: Eine Zeile Fixture, `ops.rs`, `ty.rs:58` und `checker.md` anpassen, plus Test-Erwartungen. Die Regel 216 #1 bleibt wörtlich gültig.
- **(c) Nur Literale.** `2` wird zu `2.0` verengt, Variablen bleiben strikt. Kosten: eine Sonderregel mehr, die man den Autoren erklären muss.

**Empfehlung: (b).** Die Regel 216 #1 ist der akzeptierte Entwurf, und die Mischung liefert in der Fixture nur eine Schreibersparnis. Die Änderung ist klein. Die Fehlermeldung soll »schreibe `2.0`« vorschlagen. Entscheidung des Owners: (a), (b) oder (c). Bei (a) muss 216 #1 geändert werden.

---

## Frage 2: Host-Oberfläche für Fahrzeug und Person (OPTS-221, abhängig von OPTS-223)

**Fakten**

- `check/catalogue.rs` ist ein Platzhalter. Fahrzeug: `speed` (kmh, lesend, :78-86), `throttle` (float, schreibbar, :87-95), `board_next(m, s, EUR)` (:96-108). Person: `position` mit Typ `Unknown` (:109-117), `walk_toward(Unknown, string)` (:118-126). Welt: `nearest` gibt `Unknown` zurück (:33-41).
- OPTS-223 (Snapshot, Manifest, Befehlspuffer) ist offen, ohne Branch. Es hängt an OPTS-222 (VM), das an OPTS-221 hängt (`docs/dev/issues/OPTS-223-*.md`, Strategie `219-strategy.md:136`).
- Der Owner hat D4 akzeptiert: feste Handler-Menge je Art, Schreibrecht nur für Manifest-Ausgaben (`219-strategy.md:114-115`).

**Was entschieden werden muss, in dieser Reihenfolge**

1. **D4-Umfang je Art:** welche Felder und Methoden Fahrzeug und Person haben, lesend oder schreibend, mit Einheiten und Parametertypen. Dies ist die Grundlage aller anderen Schritte.
2. **Typ von `nearest` und `position`:** Ist ein typisierter `Option`-Griff im Slice nötig (Entwurf 216 #2), oder genügt `Unknown`? Ohne Entscheidung bleibt der Checker bei `Unknown`, das nicht prüft.
3. **Aufrufkonvention der VM (OPTS-222):** wie Host-Aufrufe Argumente vom Stack holen.
4. **Manifest (OPTS-223):** Das Manifest wird die einzige Quelle. `catalogue.rs` wird daraus erzeugt, statt von Hand gepflegt.

**Empfehlung:** Schritt 1 jetzt entscheiden, aber nur für das Slice (Fixture-Namen). Schritt 4 erst mit OPTS-223 umsetzen. Bis dahin bleiben die Platzhalter; A1 ist davon nicht blockiert. Kosten bei späterer Änderung: Anpassung von `catalogue.rs` und der Checker-Tests.

---

## Frage 3: Zählender Allocator für Benches und Tests (OPTS-240)

**Fakten**

- `standards.md:436-445` (§2.10): Die Ausnahme erlaubt `unsafe` nur in `opts-omsi-view` (M-0197) und `opts-simd-math` (M-0200). Der Absatz nennt Test- und Bench-Code ausdrücklich nicht; er »behält den testbezogenen `#[allow(unsafe_code)]`-Präzedenzfall (`fuzz_parsers.rs`)«.
- Die Präzedenzfälle sind `crates/opts-omsi/tests/fuzz_parsers.rs:18`, `crates/opts-game/src/entry.rs:51` und `crates/opts-game/src/settings_screen/tests/content/facts.rs:98`.
- OPTS-240 setzt voraus, dass Test-Allokatoren unter OPTS-182 fallen. Das stimmt nicht: OPTS-182 nennt nur die zwei Milestone-Crates.
- **Der richtige Verweis:** Die Entscheidung steht in OPTS-182 (Abschnitt »Decision«, 2026-12-11/12) und in `standards.md` §2.10. Eine ADR gibt es dafür nicht. ADR 0071 ist das Replay-Format (`docs/decisions/0071-replay-format.md`, Status proposed). Es gibt keine Ausnahme-ADR in `docs/decisions/` (67 Dateien, letzte 0074) und keine in `docs/src/adr/` (19 Dateien, zweite Nummernreihe). Die nächste freie Nummer in `docs/decisions/` ist 0075 (auf `master` prüfen).
- `stats_alloc` (Desk-Notiz `iss162-178-sim-data-structures-2026-12-23.md`, Abschnitt 7) enthält das `unsafe` in der Fremdcrate; OPTS selbst enthält keines.

**Optionen**

- **(a) `stats_alloc` als Dev-Abhängigkeit.** Kein `unsafe` in OPTS. Kosten: eine Abhängigkeit; Lizenz und Supply-Chain-Prüfung nötig (nicht geprüft). Keine ADR nötig.
- **(b) `#[allow(unsafe_code)]` im Test- oder Bench-Allokator.** Kosten: Der Präzedenzfall existiert bereits; die Regel §2.10 wird um einen Satz ergänzt, ggf. mit ADR (nächste freie Nummer 0075).

**Empfehlung: (a).** Keine eigene Unsafe-Stelle, keine neue Regel, und der Präzedenzfall bleibt unberührt. Der Owner muss außerdem entscheiden, ob OPTS-182 korrigiert wird: Der Verweis »ADR 0071« ist falsch und sollte durch den Verweis auf §2.10 ersetzt werden. Das ist eine Doku-Korrektur.

---

## Frage 4: Chrono-Overlay-Kacheln und der vorab geparste Basis-Stand (OPTS-243)

**Fakten**

- `tile/streaming.rs:20-33`: Der Prefetch startet das Parsen nur für die Datei der Basis (`base_tile_path`). Das Fenster ist `PREFETCH_WINDOW = 2` (`streaming.rs:14`).
- `job/lookup/tiles.rs:77-86`: `take_prefetched_tile` entnimmt das Ergebnis (`self.parsed.take`) und verwirft es, wenn Overlays aktiv sind.
- `tile_build/begin.rs:21-22`: Danach liest `read_tile` die Basis erneut und wendet die Overlays an (`tiles.rs:90-104`).
- `opts-importer/src/map_tile_overlay.rs:32-47`: Die Overlays werden auf das Parser-Objekt `MapTile` angewandt, bevor es zu `MapTileRecord` wird. Der Prefetch liefert aber schon den `Record`. Eine Wiederverwendung braucht also entweder den `MapTile` oder eine Overlay-Anwendung auf dem Record. Letzteres bietet der Importer nicht.
- Ergebnis heute: Für jede Overlay-Kachel gibt es einen asynchronen Parse, der verworfen wird, und einen zweiten Parse auf dem Frame-Thread.
- Die Anzahl der Overlay-Kacheln lässt sich aus dem Code nicht ermitteln. Der Plan liegt in `chrono/overlays.rs:7` (`chrono.plan.overlays`). Ein Skript dafür habe ich nicht gefunden (`scripts/install_counts.py` erwähnt Chrono, ich habe nicht geprüft, ob es Overlays zählt).

**Optionen**

- **(a) Status quo.** Kein Risiko, zwei Parses pro Overlay-Kachel, einer davon verworfen.
- **(b) Den `MapTile` der Basis für Overlay-Kacheln behalten** und die Overlays auf dem Frame-Thread anwenden. Ein Parse weniger auf dem Frame-Thread. Kosten: Speicher für höchstens `PREFETCH_WINDOW` = 2 Kacheln, Änderung an Prefetch und Importer.
- **(c) Overlay-Kacheln nicht mehr vorab parsen.** Kosten gering, aber der einzige Parse läuft dann auf dem Frame-Thread. Das verschlechtert die Frame-Zeit und ist daher nicht zu empfehlen.

**Empfehlung: (b), aber erst nach der Zählung.** Der Speicher ist durch das Fenster von 2 begrenzt; die Lebensdauer ändert sich nur für diese zwei Kacheln. Wenn der Owner nur wenige Overlay-Kacheln findet, bleibt (a) die richtige Wahl. Der Owner muss also (1) die Zahl der Kacheln mit aktiven Overlays auf der Installation ermitteln und (2) entscheiden, ob bei hoher Zahl (b) umgesetzt wird.

---

## Was der Owner beantworten muss

| # | Frage | Antwort-Optionen |
| :- | :--- | :--- |
| 1 | `int` → `float` | (a) behalten, (b) strikt mit `2.0`, (c) nur Literale |
| 2 | D4-Umfang Fahrzeug/Person; `nearest`/`position` typisiert? | Liste je Art; Ja/Nein zu `Option`-Griff |
| 3 | Allocator | (a) `stats_alloc`, (b) Test-`allow`; OPTS-182-Verweis korrigieren? |
| 4 | Overlay-Kacheln | Zahl der Overlay-Kacheln nennen; (a), (b) oder (c) |
