# Optimierung des lokalen CI-Gates (Recherche, 2026-12-27)

Status: Recherche, nur Lesen. Keine Änderung am Code, kein Build, kein Gate-Lauf.
Grundlage: `scripts/local_ci.py`, `scripts/ci/README.md`, `scripts/ci/checks/*.py`,
`scripts/ci/cilib.py`, `scripts/prflow/{gate,lock,lifecycle}.py`, `scripts/prflow/README.md`,
`scripts/pre-commit`, `CONTRIBUTING.md`, die Logs unter `target/local-ci/` in den Worktrees.

## Zusammenfassung

- Das Merge-Gate (`--all --os all --strict`) läuft sequenziell und braucht je nach Systemlast 1 000 bis über 3 000 s. `60-test` ist der größte Posten (1 048 bis 3 001 s gemessen, in einem überlasteten Lauf 11 457 s).
- Die größten Hebel sind: Tests nur im Merge-Gate (schon so), ein Zwischen-Tier für Commits ohne Tests, Wiederverwendung der Hook-Ergebnisse und das Parallelisieren der Module, die nicht kompilieren.
- Die Parallel-Fehler dieser Sitzung sind erklärbar: `prflow` setzt den Build-Lock, direkte Aufrufe von `local_ci.py` in den Worktrees nicht. Drei Läufe liefen gleichzeitig ohne Lock.
- Der `OSError [Errno 22]` in `run_module` ist sehr wahrscheinlich ein Fehler im Runner: ein Schreibfehler auf stdout beendet das ganze Gate. Ein Traceback liegt nicht vor, die Ursache ist deshalb nicht bestätigt.

## 1. Scope (welche Arbeit das Gate tut)

Gemessene Dauern (Sekunden, Bereich über die Läufe; Last schwankt stark):

| Modul | Dauer | Anmerkung |
| :--- | :--- | :--- |
| 60-test | 1 048 bis 3 001 (11 457 im Überlastlauf) | größter Posten |
| 65-other-os | 167 bis 974 | zwei fremde Targets, plus ein Doppellauf von Clippy für das eigene System |
| 55-check | 35 bis 1 085 | warm 35 s, kalt bis 1 085 s |
| 50-clippy | 56 bis 815 | kalt teuer |
| 70-rustdoc | 54 bis 532 | Doc-Build |
| 15-format | 83 bis 167 | ein `cargo fmt -p` je Workspace-Paket |

| Option | Was ändert sich | Ersparnis (geschätzt) | Risiko gegen die Regeln | Aufwand |
| :--- | :--- | :--- | :--- | :--- |
| A. Doppelten Schritt in 65 entfernen | Der Schritt "clippy for this system" ruft denselben Befehl wie 50-clippy auf. Der Kommentar sagt, das Ergebnis werde wiederverwendet, tatsächlich läuft cargo erneut (203 s im Überlastlauf). | bis ca. 200 s bei kalter oder belasteter Maschine, warm wenige Sekunden | gering. Das Modul bleibt, nur der Schritt fällt weg (Modul-Mirror-Test prüft Befehle, nicht Schritte). | klein |
| B. 55-check nach 50-clippy nur als Nachweis | Clippy prüft alle Targets mit allen Features und ist eine Obermenge von `cargo check` mit Standard-Features. Check bleibt als Modul (CI-Spiegel, Test `test_every_workflow_command_has_a_module`), prüft aber nur Standard-Features neu. | warm 35 s, kalt bis 1 085 s (abhängig vom Cache, nicht sauber getrennt gemessen) | gering; nur wenn der Feature-Unterschied vernachlässigbar ist. Ob das so ist, ist nicht gemessen. | klein |
| C. 15-format als ein Aufruf | Ein `cargo fmt --all` schlägt unter Windows an der Befehlszeilenlänge fehl (os error 206, im Modul selbst dokumentiert). Alternative: `rustfmt --check` in Dateigruppen. | Die Kosten sind N Cargo-Starts. Bei Wegfall der Schleife wahrscheinlich 50 bis 150 s, nicht gemessen. | gering, Abdeckung bleibt gleich | mittel |
| D. Zwischen-Tier für Commits ohne Tests | Neues Tier "commit": Module 10 bis 50 plus 70-rustdoc, ohne 60 und 65. Entspricht dem Pre-Commit-Hook. `advance` nutzt heute `--fast`, das nichts kompiliert. | Entfällt pro Commit 60 und 65, also 1 200 bis 3 900 s. Der Merge-Lauf bleibt voll. | Mittel. CLAUDE.md §4: `--fast` nie als Merge-Gate, ein Commit-Tier ist kein `--fast`. Der Merge-Lauf muss unverändert vollständig sein. | mittel, braucht Owner-Entscheidung |
| E. Testauswahl nach Änderung (nur geänderte Crates) | `cargo test -p <geändert>` statt Workspace | nicht gemessen, abhängig vom Schnitt der Crates | hoch. CLAUDE.md §4 fordert den vollen Testlauf mit `--no-fail-fast`. Nur für Commit-Tier denkbar, nicht fürs Merge. | groß |
| F. Gemeinsames Profil | Clippy und Test nutzen schon dasselbe dev-Profil. Ein eigenes CI-Profil mit weniger Debug-Info (`debug = 0` oder nur Zeilentabellen) würde Link-Zeit und Platz senken. | nicht gemessen | mittel: Test-Verhalten kann sich ändern; Fehlerausgaben mit Zeilennummern verlieren Info | mittel |

## 2. Timing (wann das Gate läuft)

Ist-Stand laut `scripts/prflow/README.md`: `advance` = `--fast` auf dem Kopf; `merge` = voller Lauf auf dem exakten Commit, und nur wenn für den Kopf noch kein Pass existiert. Der Hook (`scripts/pre-commit`) prüft Clippy, Rustdoc, Format, Links usw. auf dem Index-Baum, ohne Tests, und schreibt bei Erfolg eine Evidenz mit Tree- und HEAD-Hash.

| Option | Was ändert sich | Ersparnis (geschätzt) | Risiko gegen die Regeln | Aufwand |
| :--- | :--- | :--- | :--- | :--- |
| G. Pass je Commit-Hash cachen | Ist schon so angelegt: ein Pass für den Kopf wird wiederverwendet. Nur prüfen, dass ein erneuter Merge-Aufruf nichts neu baut. | pro Merge vermeidbarer Vollauf (1 000 bis 3 000 s), nur bei wiederholten Aufrufen | keins; die Regel "gegated Commit = gemergter Commit" bleibt, weil der Hash identisch ist | klein (Prüfung) |
| H. Hook-Evidenz für Clippy, Rustdoc, Format wiederverwenden | Der Merge-Lauf übernimmt die Ergebnisse 15, 50, 70 für einen Commit, dessen Baum-Hash mit der Hook-Evidenz übereinstimmt. | 50 bis 815 s, 70 bis 532 s, 15 bis 167 s pro Merge | mittel. CLAUDE.md §4 verlangt, dass lokales CI auf dem gemergten Commit läuft; mit Baum-Gleichheit ist das vertretbar, aber es ändert die Gate-Semantik. Ein `--no-verify`-Commit erzeugt keine Evidenz, das bleibt zulässig. Owner-Entscheidung nötig. | mittel |
| I. Schwere Module nur beim Merge | 60 und 65 laufen schon nur im Vollauf. Mit Option D bleibt das so. | siehe D | siehe D | siehe D |
| J. Module 75 bis 90 aus dem Merge-Lauf nehmen | Sie laufen nur, weil `--all` gesetzt ist; 90-hardware-targets dauerte 144 s. | 10 bis 150 s | hoch. Der Merge-Lauf verlöre Abdeckung, die CONTRIBUTING.md als Gate ausweist. Nicht empfohlen. | klein |

## 3. Parallel oder asynchron

Fakten:
- `local_ci.py` führt die Module strikt nacheinander aus (`for index, module in enumerate(chosen)`).
- `prflow/gate.py` hält den Build-Lock (`build_lock`) über den ganzen Lauf. Der Lock liegt im gemeinsamen Git-Verzeichnis und gilt damit für alle Worktrees des Repos. `lock.py` nutzt unter Windows `msvcrt.locking` mit Abfrage alle 2 s, ohne Warteschlange.
- Die Worktree-Läufe dieser Sitzung (Zeitstempel 14:01 bis 14:15 Uhr UTC, u. a. `20261226T140112Z`, `140541Z`, `140828Z`, `140931Z`, `141220Z`, `141504Z`) liefen direkt mit `local_ci.py`, ohne den Lock. Das erklärt die Speicherfehler: `rustc-LLVM ERROR: out of memory` und die Meldung zur Auslagerungsdatei. Der Lock hätte sie verhindert.
- Die Datei `cargo-seq.sh` und `seq-run.sh` liegen nicht im Repo. Ob sie denselben Lock nutzen wie `prflow`, ist nicht prüfbar.

| Option | Was ändert sich | Ersparnis (geschätzt) | Risiko gegen die Regeln | Aufwand |
| :--- | :--- | :--- | :--- | :--- |
| K. Lock in `local_ci.py` selbst nehmen | Der Runner nimmt den Build-Lock für die Build-Gruppen selbst, unabhängig vom Aufrufer. | verhindert Speicherfehler, spart Zeit durch Vermeidung von Abstürzen (Lauf 140931: 11 457 s, dann FAIL) | keins; passt zu CLAUDE.md §4 ("nie zwei Rust-Builds parallel") | klein |
| L. Nicht kompilierende Module nebenläufig | 10, 15, 20, 25, 30, 35, 40, 45, 80, 82, 84, 86, 88 laufen in einem zweiten Strang, während die Build-Kette unter dem Lock läuft. | ca. 200 bis 300 s pro Gate (15 bis 167 + 30 bis 80 + 26 bis 48 + kleinere) | gering. Logs bleiben getrennt pro Modul. Netzwerkmodule 80 und Format sind nicht kompilierend, aber `cargo metadata`-Sperren sind möglich; nicht getestet. | mittel |
| M. Speicherlimit im Lauf | Bei Läufen ohne Lock `CARGO_BUILD_JOBS` begrenzen (z. B. 4 auf 16 GB) oder Parallelität von rustc drosseln. | verhindert OOM; Zeitgewinn nicht gemessen | gering | klein |
| N. Hintergrund-Lauf mit Warteanzeige | Gate per Hintergrundprozess starten und per Log-Datei verfolgen statt blockierend. | keine Rechenzeit gespart, nur Blockade des Agenten | gering | klein |

### Der OSError [Errno 22] in `run_module`

Stelle: `scripts/local_ci.py`, Zeile 109 (`print(line.decode(...), flush=True)` in der Schleife über `process.stdout`). Der Aufruf liegt in `run_module` ohne `try`; `run_all` und `main` fangen ihn ebenfalls nicht ab.

Wahrscheinliche Ursache: Unter Windows liefert ein Schreiben in eine Pipe, deren Leseseite geschlossen ist, `OSError` mit Errno 22 (EINVAL), nicht EPIPE. Das passiert, wenn der Aufrufer die Ausgabe früh abbricht, etwa über `| head` oder durch einen Timeout des Harness. Die Ausnahme beendet dann den Runner, die `summary.txt` wird nicht fertig geschrieben, und das Kind-Modul bekommt selbst einen Schreibfehler.

Nicht bestätigt: Im Log liegt kein Traceback dieses Fehlers (einziges Traceback in den Logs betrifft `test_local_ci.py`). Die Ursache ist daher nur plausibel, nicht gemessen.

Bewertung: Ja, das ist ein Fehler, der behoben werden sollte. Eine Konsolenausgabe darf das Gate nicht abbrechen; das Log ist vollständig, und das Ergebnis hängt an Exit-Code und Summary. Fix: `print` in `try/except OSError` setzen, die Datei weiter schreiben, und die Summary in einem `finally` schreiben. Der Lauf sollte dann mit FAIL oder Summary enden, nicht mit einem Abbruch.

## Empfohlene Reihenfolge

1. **Runner-Fehler beheben** (Option K und OSError-Fix): Lock im Runner nehmen, Konsolenschreibfehler abfangen, Summary immer schreiben. Klein, ohne Regelkonflikt. Danach Test in `scripts/test_local_ci.py` ergänzen, der den Abbruch simuliert.
2. **Doppelte und teure Schritte streichen** (A, B, C): Doppelten Clippy-Schritt in 65 entfernen, 15-format auf eine Dateiliste umstellen, 55-check als Nachweis belassen. Messung vorher und nachher mit denselben Läufen.
3. **Nebenläufigkeit und Hook-Evidenz** (L, dann H nach Owner-Entscheidung): Nicht kompilierende Module parallel laufen lassen; danach Entscheidung, ob Hook-Evidenz für Clippy, Rustdoc und Format im Merge-Lauf gilt. Option D (Commit-Tier) erst nach Owner-Entscheidung.

## Offene Fragen an den Owner

1. Darf der Merge-Lauf Ergebnisse des Hooks für Clippy, Rustdoc und Format übernehmen, wenn der Baum-Hash gleich ist (Option H)? Das ändert die Gate-Semantik in CLAUDE.md §4.
2. Soll es ein Commit-Tier ohne Tests geben (Option D), das `advance` ersetzt?
3. Nutzen `cargo-seq.sh` und `seq-run.sh` denselben Lock wie `prflow/lock.py`? Sonst laufen Gates weiter parallel.
4. Wie viele Workspace-Pakete gibt es (Dauer von 15-format hängt davon ab)? Und wie groß sind die `target/`-Verzeichnisse je Worktree? Das ist für Speicher und Platte nicht gemessen.
5. Sollen Läufe ohne Lock überhaupt erlaubt sein, oder soll der Runner sie ablehnen?

Nicht gemessen: Anteil der Feature-Kombinationen an 50 und 60, Ersparnis von C, F und L. Alle Schätzungen oben sind aus den Logs abgeleitet, nicht aus Testläufen.
