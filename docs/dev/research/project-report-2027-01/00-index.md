# Projektbericht OPTS, Stand 2027-01-01

Zusammenstellung der acht Berichtsteile. Grundlage sind `origin/master` (df9593de) und die Planungsdateien.
Die Teile sind von Haiku-Agenten geschrieben und von der Leitung geprüft. Was Schluss-folgerung ist, steht unten als solche.

## 1. Stand in einem Satz

OPTS ist bei `v0.1.0` (Workspace-Version). Die Fahrzeugsimulation, das Laden von Karten, Steuerung, Ton, Grafik und Menüs laufen in Grundzügen. Ein 1.0 ist im Projekt **nicht definiert**: ROADMAP endet bei `v0.1.0-alpha` (ROADMAP.md, Zeile 312).

## 2. Zahlen

| Bereich | Stand | Quelle |
|---|---|---|
| Planungstickets | 305 Dateien, 221 offen (121 in Arbeit, 99 geplant, 1 blockiert) | 03 |
| Offene Tickets ohne offenen Blocker | 202 von 221 | 03 |
| Offene Tickets mit Entscheidungsvorlage | 122 (281 Fragen) | 03 |
| Meilensteine | 205 Dateien, 106 offen | 01 |
| Board-Karten | 478: 254 erledigt, 135 in Arbeit, 89 offen | 02 |
| 1.0-Kriterien (vorgeschlagen) | 18: 12 teilweise oder ganz erfüllt, 4 fehlen | 08 |

## 3. Wo es hakt

1. **Entscheidungen, nicht Code, bremsen.** Die meisten offenen Tickets warten auf eine Owner-Entscheidung oder auf Daten. Der Blocker-Graph ist dünn (23 Kanten, keine Zyklen).
2. **Fehlende Messungen.** Vier Performance-Korrekturen sind auf master, aber keine hat eine Messung danach. Die entscheidenden Zahlen brauchen einen Lauf auf deinem Rechner (Spandau, je fünf Läufe, Kaltstart dreier Karten).
3. **Karten und Karten-Status stimmen nicht.** 77 Karten schreiben den Marker in Backticks, den die Prüfwerkzeuge nicht lesen. 22 offene Karten liegen unter „Recently Done“. 19 verwiesene Ticket-IDs haben keine Datei.
4. **Zwei Commits ohne Build auf master.** `8c0df16d` (OPTS-042) und `689d801f` (OPTS-052, als erledigt markiert) sind als `wip(...): not built` mit übersprungenem Hook eingespielt. CLAUDE.md §2 und §5 verbieten das. Sie brauchen einen Gate-Lauf oder ein Revert.
5. **Gate ist in dieser Umgebung rot.** `scripts/test_asset_check.py::test_other_version_than_pinned_is_refused` ist nicht abgeschlossen: liegt ein echter gltf-Validator im eigenen `node_modules`, findet Node ihn zuerst. Ohne Validator wird 28-assets übersprungen, und `--strict` zählt das als Fehler. Die Validator-Version ist nicht im Repo festgelegt.
6. **Karten-Inhalte sind blockiert.** Die sechs Kartenfehler (Ahlheim ×3, Köln, Bremen, Berlin) brauchen Screenshots oder Positionen des Projektleiters.
7. **Gamepad und Lenkrad sind nicht gebaut.** OPTS-049 und OPTS-285 widersprechen sich, welcher Meilenstein das besitzt.
8. **Blender-Kette steht.** Kein Blender-Binary hier; OPTS-208 Schritt 2 und OPTS-210 sind gestoppt.
9. **Anima-Compiler fehlt.** ADR-0061 ist angenommen, es gibt aber noch kein `opts-anima`-Crate.

## 4. Zehn-Tage-Plan bis 1.0 (Vorschlag, gewichtet)

Der Plan setzt voraus, dass die unten genannten Owner-Entscheidungen bis Tag 2 fallen. Ohne sie ist 1.0 in zehn Tagen nicht erreichbar, weil die Arbeit sonst an Entscheidungen hängt.

**Tag 1 bis 2: Gate und Sauberkeit (Gewicht hoch, Aufwand klein)**
- Validator-Test hermetisch machen (Test-Isolation, eigenes Ticket).
- Validator-Version im Repo festlegen.
- Die zwei `wip`-Commits prüfen oder zurücknehmen.
- Board-Marker in Backticks vereinheitlichen; 22 falsch eingeordnete Karten korrigieren.
- Planung neu erzeugen (`planning.py generate`), damit die Übersichten stimmen.

**Tag 2: Entscheidungen einholen (Owner)**
- Definition von 1.0 bestätigen oder ändern (Bericht 08, Abschnitt 5).
- Gamepad und Lenkrad: in 1.0 oder später (Bericht 06).
- Karriere nach 1.0 (Bericht 08).
- Performance: Ziel 30 fps auf niedrigen Einstellungen (Bericht 04) und die Messungen auf deinem Rechner.

**Tag 3 bis 5: Spielbarkeit (Gewicht hoch)**
- Ein Fahrplan mit Fahrgästen und KI-Verkehr auf einer Karte: Ablauf prüfen, Fehler schließen (Bericht 05).
- Speichern und Laden absichern (Bericht 08, Kriterium Speichern).
- Kartenfehler: Screenshots oder Positionen vom Projektleiter einholen, dann beheben.

**Tag 6 bis 7: Bedienung und Einstellungen (Gewicht mittel)**
- Steuerung und Einstellungen: Tastenkonflikte (Tab auf dem Bus, OPTS-312), Konfliktcode entfernen.
- Eine Nutzerprüfung im Labor (OPTS-288) als Abnahme.

**Tag 8 bis 9: Dokumentation und Veröffentlichung (Gewicht mittel)**
- Benutzerhandbuch (fehlt laut Bericht 08).
- Release-Pipeline: Paket und Veröffentlichung (fehlt laut Bericht 08; Meilenstein M-0036 hat keine Datei).

**Tag 10: Abnahme**
- Vollständiger Merge-Check auf dem Release-Commit.
- Kriterienliste abhaken, offene Punkte als Tickets nach 1.0 verschieben.

**Ausdrücklich nicht in zehn Tagen:** Anima-Compiler, Blender-Kette, Karriere, Wasser-Rendering, Windows- und macOS-Läufe. Sie gehören nach 1.0.

## 5. Ehrlicher Vorbehalt

- Die 1.0-Kriterien sind **Vorschlag**, kein beschlossener Stand.
- Die zehn Tage sind eine Schätzung ohne Messung. Die Spielläufe und Messungen auf deinem Rechner sind der größte Unsicherheitsfaktor.
- Die Zahlen sind aus den Planungsdateien gezählt. Die Zählungen widersprechen sich an einzelnen Stellen (Bericht 01 und 02 nennen unterschiedliche Werte bei Entwürfen und Karten).

## 6. Einzelberichte

- [01 Roadmap-Stand](01-roadmap-state.md)
- [02 Board-Stand](02-board-state.md)
- [03 Prioritätsliste und Ticket-Graph](03-priority-and-graph.md)
- [04 Themen: Performance und Rendering](04-themes-performance-rendering.md)
- [05 Themen: Inhalte, Fahrzeuge, Simulation](05-themes-content-vehicles-sim.md)
- [06 Themen: Bedienung, Werkzeuge](06-themes-ui-controls-tooling.md)
- [07 Themen: Anima, Toolkit, Doku, Recht](07-themes-scripting-toolkit-docs.md)
- [08 Version 1.0: Kriterien und Lücke](08-v1-criteria-and-gap.md)
