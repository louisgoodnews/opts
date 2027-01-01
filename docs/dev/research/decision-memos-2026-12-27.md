# Entscheidungsmemos für owner-blockierte Tickets (2026-12-27)

Stand: Branch `agent/decision-memos-2026-12-27` von `origin/master`. Nur Dokumentation: kein Rust, kein Build, kein Spiellauf. Entschieden wird nichts; jedes Memo nennt eine Empfehlung.

Geprüft wurden: die Ticketdatei (vollständig), die im Ticket zusammengefassten Recherchenotizen (nicht vollständig gelesen), und Stichproben im Code und in der Roadmap. Die Stichproben stehen je Ticket unter „Geprüft“.

## Übersicht

| Ticket | Blocker | Empfehlung in einem Satz |
| :--- | :--- | :--- |
| 043 ABS/ASR | Recherche | Schweregrad „minor“ lassen; Skriptlogik mit OMSI-Installation prüfen |
| 044 Kollision | Owner | Nur Kontaktereignis und Kettentest; Fußgänger und Crashmode-Pole ausschließen |
| 045 TrackIR | Owner | Ja, über opentrack-UDP; nativer SDK-Backend vorerst nicht |
| 047 Karriere | Owner | Ja, erster Schnitt nur Geld, an M-0156 gebunden |
| 049 Eingabegeräte | Owner, Redaktion | M-0142-Statuszeile an M-0035 angleichen; Lenkpult nach OPTS-045 |
| 051 Sharing | Owner | Manuelle Dateien plus statischer Git-Index; kein Hosting |
| 052 Komponenten | Owner | In M-0135 führen; M-0169 schließen |
| 054 Notdienste | Owner | Vorhandene Gruppenlisten nutzen; kein `global.cfg`-Schalter |
| 081 SD200 | Spiellauf | Screenshot-Vergleich im Spiel durchführen |
| 133 Glas-Klassifikation | Recherche | Reine Funktion mit Test; keine Entscheidung nötig |
| 134 AO-Wechselwirkung | Recherche | Zwei Tests ergänzen; keine Entscheidung nötig |
| 143 Glasfassade | Owner, Spiellauf | Fassade festlegen, dann Owner-Blick |
| 145 Prozedural-Editor | Owner (Epic) | Warten auf M-0051; Vegetation zuerst spezifizieren |
| 159 Static merging | Bench | Bench auf ruhigem Rechner, dann Standard festlegen |
| 161 Bodenmischung | Messung | Frame-Trace und Bench von `mask_array`, dann neu schneiden |
| 163 Zero-copy-Lesen | Messung, Owner-Schwelle | Erst messen; Schwelle 10 % vom Owner bestätigen |
| 164 Abgeleitete Daten | Messung | Kaltkosten je Produkt messen; erstes Produkt wählen |
| 165 Frame-Budget | Entwurf, Messung | Design schreiben: Frame-Ziel, Kostenklassen, p90-Fenster |
| 168 N4-Store | Messung | Wie 164; dieselbe Messung |
| 171 Spiegel-Reprojektion | Messung, Owner-Freigabe | Frame-CPU bei Rate 1, 2 und Reprojektion messen |
| 174 Spatial lanes | Messung | Hindernis-Durchlauf messen; Crate erst danach |
| 175 OMSI-View | Messung | Kein Crate; erst messen |
| 178 SIMD-Mathe | Messung | Skalar-Bench `idm_batch`; Crate nur bei Gewinn |
| 181 Frame-Ledger | Metrik fehlt | Entschieden; 30-%-Schwelle als Messgröße definieren |
| 184 Traffic-Index | Owner-Bestätigung | Modul zuerst; Crate erst nach Bench |
| 185 Frame-Ziel | Umsetzung | Entschieden (60/30 fps); Governor-Zuordnung fehlt |
| 186 Kaltmessung | Spiellauf | Zwei Referenzkarten kalt messen |
| 194 Tempomat | Owner | Ab 20 km/h; `t` ist belegt, eigene Taste wählen |
| 195 Spurhalteassistent | Owner, Messung | Pfadmitte als Spur, nur Hinweis; Spurbreite prüfen |
| 196 Begrüßung | Owner, Spiellauf | „Distanz“ = räumlich; Lizenz der Sprachdateien klären |

## A. Owner-Entscheidung

**044 Kollision über die erste Version.** Frage: Welche „Not yet“-Punkte sind im Umfang? Optionen: (A) alle, inklusive Fußgänger; Kosten hoch, Risiko Scope-Creep. (B) Kontaktereignis `coll_energy` und Kettentest; Kosten gering. (C) Nichts, nur Seite bereinigen. Empfehlung: B, weil Kettenschub und Anfahrbremsung bereits existieren und nur die Seite veraltet ist. Vorher: Kettentest schreiben und laufen lassen (nicht gebaut). Erster Schritt: „Not yet“-Liste mit Umfang und Grund ergänzen. Geprüft: `chain.rs:12`, `obstacles.rs:84`.

**045 TrackIR.** Frage: Im Umfang oder nicht? Optionen: (A) Ja, nur UDP-Empfänger für opentrack; plattformübergreifend, Kosten klein, Risiko: opentrack-Lizenz und Paketformat ungeprüft. (B) Zusätzlich nativer TrackIR-SDK-Backend; Windows only, Vertragsbedingungen nicht gelesen. (C) Nein, Zeile in Matrix und Register. Empfehlung: A. Vorher: Paketlayout aus opentrack-Quelle bestätigen. Erster Schritt: Lizenzprüfung der opentrack-Dateien (kein Entscheid nötig). Geprüft: `head_track/device.rs` ist ein No-op-Backend.

**047 Karriere.** Frage: Ist Karriere im Umfang von M-0167? Optionen: (A) Ja, erster Schnitt mit Geld, Fahrzeugen, Schicht; Kosten mittel, Risiko doppelte Geldmodelle. (B) Ja, aber erst nach M-0156. (C) Nein, Vision-Zeile ändern. Empfehlung: B, mit Geld aus dem Kassenmodell. Vorher: Kosten und Fahrpreis festlegen. Erster Schritt: Ein Geldmodell-Dokument, das M-0156 referenziert. Geprüft: `career.rs` mit Platzhalterwerten, ohne Integrationstest.

**049 Eingabegeräte.** Frage: Gehört das Lenkpult in den Umfang? Die Statuszeile von M-0142 widerspricht ihrem eigenen Umfangsabschnitt; das ist eine Redaktionsfrage. Optionen: (A) Lenkrad und Gamepad bei M-0035, Pult erst nach OPTS-045; geringe Kosten. (B) Pult über das Register; Risiko: Pult hat keine Testhardware. (C) Pult über das Steuerprotokoll; nur für Werkzeuge gedacht. Empfehlung: A. Erster Schritt, ohne Entscheidung: Statuszeile von M-0142 an M-0035 angleichen. Geprüft: M-0142 Zeilen 7 und 30; `force_feedback.rs`.

**051 Sharing.** Frage: Hostet die erste Version etwas? Optionen: (A) Nur manuelle Dateien; kein Konto, kein Dienst; Nutzer tauschen selbst. (B) Statischer Git-Index; geringe Kosten, Risiko Repaketierung von OMSI-Assets (ADR-0002). (C) mod.io oder Workshop; externer Dienst, Konto, Moderation. Empfehlung: B, ohne Hosting von Assets. Vorher: Workshop-Antwort für OMSI 2 bestätigen (Store-Seite nicht abgerufen). Erster Schritt: Abschnitt in M-0031 ergänzen.

**052 Komponentenwechsel.** Frage: Gehören Anzeigen, Bordrechner und Fahrscheindrucker in M-0135? Optionen: (A) Ja, mit Modul-Schema und eigenen Skripten/Triggern; Kosten mittel. (B) Nein, neuer Vorschlag; Risiko: zweites Override-System. Empfehlung: A. Die Scope-Notiz in M-0135 vom 2026-11-25 erfüllt das Done-when bereits; M-0169 sagt noch „nicht genehmigt“ und muss angeglichen werden. Erster Schritt: M-0169 schließen. Geprüft: M-0135 enthält keine der Begriffe.

**054 Notdienste.** Frage: Welcher Schalter steuert Notdienste? Optionen: (A) Vorhandene Gruppenlisten `unsched_vehgroups.txt` und Dichte nutzen; kein neues Feld, Kosten gering. (B) Eigener Projektschalter; Risiko: Abweichung vom Kartenformat. (C) Schalter in `global.cfg` erfinden; widerspricht dem Format. Empfehlung: A. Die Sirenenpriorität steht laut Recherche in M-0049 Phase E, nicht in M-0111. Vorher: Spiellauf auf einer Karte. Erster Schritt: Formatseite um „kein Schalter in global.cfg“ ergänzen. Geprüft: keine Roaming-Taste im Parser; `TrafficPriority` nur Null-Eingabe (`cab.rs:49`).

**143 Glasfassade.** Frage: Welche Fassade und wer nimmt sie ab? Optionen: (A) Eine Fassade nahe der Route, Owner-Blick; Kosten gering. (B) Mehrere Fassaden; Kosten höher. (C) Nur Testbild; Risiko, dass die Prüfung wertlos ist. Empfehlung: A. Vorher: Screenshot mit und ohne AO. Erster Schritt: Fassade im Kartenlauf auswählen (ohne Entscheid).

**145 Prozedurale Erzeugung.** Frage: Welche Feldreihenfolge und Formate? Optionen: (A) Vegetation zuerst (passt in `NativeObject`); Kosten gering. (B) Straßen und Schienen zuerst; braucht Spline-Modell, das es nicht gibt. (C) Warten auf M-0051. Empfehlung: A, aber Umsetzung erst nach M-0051. Offen: Spline-Layout, Mesh-Format, Geländehöhe, ID-Regel (Entscheid 0063). Lizenzfrage OSM (ODbL) beim Owner. Erster Schritt: Spezifikation der Vegetation unter `docs/src/`.

**194 Tempomat.** Frage: Ab welcher Geschwindigkeit, und wie wird abgebrochen? Optionen: (A) Ab 20 km/h; Bremse, zweites Drücken und Leerlauf brechen ab; Kosten gering. (B) Ab 5 km/h; Risiko im Stadtverkehr. (C) Gefälle bremst mit; Kosten höher. Empfehlung: A, ohne Gefällebremse. Die Taste `t` ist bereits Standard der Aktion `ticket` (`vehicle_keys/table.rs:118`); der Owner wählt eine freie Taste. Vorher: `keyboard.cfg` der OMSI-Installation prüfen. Erster Schritt: Tastenliste der freien Kandidaten erstellen.

**195 Spurhalteassistent.** Frage: Woran richtet sich der Assistent? Optionen: (A) Mitte des `[path]`-Splines; Kosten gering, Risiko Spurbreite ungeprüft. (B) Mitte mit Breite aus `[path]`; braucht Breitennachweis. (C) Nur Hinweis, kein Lenken; geringste Wirkung. Empfehlung: A als reinen Hinweis, nur Spielerbus. Vorher: Ob `[path]`-Breite die volle Spurbreite ist, im Korpus prüfen. Erster Schritt: Abnahmekriterien nach Entscheid schreiben. Geprüft: Breite wird geparst, aber nicht gelesen (`segments.rs:40`).

**196 Begrüßung.** Frage: Was heißt „Distanz“, und wer klärt die Lizenz? Optionen: (A) Räumlich, Referenz 1 m, Maximum 41 m; Kosten mittel. (B) Anderer fester Abstand; Kosten gering. (C) Lizenz vorab klären, sonst keine Auslieferung. Empfehlung: A, plus Lizenzprüfung durch den Owner. Vorher: Spiellauf mit Datum und Karte. Erster Schritt: Tür-Position an die Begrüßung übergeben, ohne Lautstärkeänderung. Geprüft: `greeting.rs:44-46` ohne `.spatial`.

**184 Traffic-Index.** Frage: Crate oder Modul? Die Entscheidung vom 2026-12-11 (ADR 0065, neues Crate) steht; M-0185 hat Teile ohne Crate gelandet. Optionen: (A) Modul zuerst; geringe Kosten. (B) Crate wie entschieden; Kosten höher, Risiko unnötiger Schnitt. Empfehlung: A, bis der Bench zeigt, dass ein Crate nötig ist. Erster Schritt: Bestand von `opts-traffic-lanes` prüfen. Geprüft: `opts-spatial-lanes` existiert nicht.

## B. Messung nötig (Spiellauf oder Bench)

**081 SD200.** Messung: Screenshots an den Positionen der OMSI-Referenz im Spiel. Schwelle: keine Zahl, Vergleich von Achsenregeln. Fehlt: OMSI-Referenzbilder des Owners. Erster Schritt: Positionsliste anlegen.

**159 Static merging.** Messung: Bench, fünf Wiederholungen, drei Szenen, ruhiger Rechner. Schwelle: fehlt im Ticket; Recherche nennt 16 bis 18 % in zwei von drei Szenen. Empfehlung: Standard erst nach Bench. Erster Schritt: Bench-Plan schreiben. Geprüft: `graphics.static_merging` existiert.

**161 Bodenmischung.** Messung: Bench bei 256 und 512 Pixeln, vier Schichten; Frame-Trace von `terrain.material`. Schwelle: kein Rückschritt, Zahl fehlt. Empfehlung: Trace zuerst, dann neu schneiden. Geprüft: `compose_tile_ground` hat keinen Spielaufrufer.

**163 Zero-copy-Lesen.** Messung: Parser und Kaltladen von drei Karten, vor und nach. Schwelle: Owner-Marge, Vorschlag 10 %. Empfehlung: Nur sichere Kopien; kein mmap (Undefined Behaviour). Erster Schritt: Anteil von Lesen und Kopieren am Kaltladen messen.

**164 Abgeleitete Daten.** Messung: Kaltkosten je Produkt. Schwelle: warm mindestens zweimal schneller auf zwei von drei Karten. Empfehlung: ein Produkt zuerst, Instancing-Mesh. Erster Schritt: Kaltkosten-Aufteilung messen.

**165 Frame-Budget.** Messung: p99 bei 60-Sekunden-Fahrt. Schwelle: p99 fällt; Zeit bis zur letzten Kachel plus 30 % (OPTS-181). Fehlt: Frame-Ziel ist entschieden, aber Kostenklassen und p90-Fenster nicht. Erster Schritt: Design-Entwurf in M-0186.

**168 N4-Store.** Wie 164: Warm mindestens zweimal schneller; gleiche Messung. Empfehlung: erst 164 messen. Erster Schritt: Schlüssel-Spezifikation prüfen.

**171 Spiegel-Reprojektion.** Messung: Frame-CPU bei Rate 1, 2 und Reprojektion; visueller Vergleich im Rauschbereich. Owner-Freigabe Q10. Empfehlung: Messung zuerst; Reprojektion erst bei Freigabe. Erster Schritt: Eigenes Material für virtuelle Paneele; keine Entscheidung nötig.

**174 Spatial lanes.** Messung: Hindernis-Durchlauf bei 5 000 Agenten, 50 Hindernissen, Schwelle unter 1 ms (Schätzung). Empfehlung: messen, dann Crate. ADR 0065 fehlt. Erster Schritt: Basislinie messen.

**175 OMSI-View.** Messung: Kaltladen vor und nach; kein Crate. Empfehlung: kein neues Crate, bis Messung rechtfertigt. Erster Schritt: Messplan.

**178 SIMD-Mathe.** Messung: `idm_batch`-Bench mit Bit-Test; Schätzung 2× bis 4×. Owner: ADR 0069 und Umfang von `unsafe`. Empfehlung: skalare Version zuerst. Erster Schritt: skalarer Referenzpfad.

**181 Frame-Ledger.** Entschieden: Ledger, sichtbare Verzögerung akzeptiert. Fehlt: Messgröße für die 30 %. Empfehlung: Metrik definieren, nicht neu entscheiden. Erster Schritt: Metrik in die Renderstatistik aufnehmen.

**185 Frame-Ziel.** Entschieden: 60 fps hoch, 30 fps niedrig. Fehlt: Zuordnung im Governor; `constants.rs` hat nur ein Ziel. Erster Schritt: Zuordnung im Code, ohne Entscheid.

**186 Kaltmessung.** Entschieden: zwei weitere Karten kalt messen. Fehlt: Lauf. Empfehlung: Lauf nach Protokoll §8. Erster Schritt: Kartenliste festlegen.

## C. Recherche fehlt

**043 ABS/ASR.** Die Notiz „kein ABS“ ist veraltet: `aids.rs` und `forces.rs:74-117` existieren, die Commit-Nachricht 53241a8e ist WIP ohne Build. Frage: Welches Skript steuert ABS, und liest OPTS es? Optionen: (A) Schweregrad minor, Dokumentation; gering. (B) Major, wenn nur OPTS-Schlupf fehlt; mittel. Empfehlung: A. Vorher: OMSI-Installation. Erster Schritt: Tests für `aids.rs` schreiben.

**133 Glas-Klassifikation.** Keine Entscheidung nötig, aber kein Test. Empfehlung: reine Funktion mit Test für Glas, Spiegel, Wasser. Erster Schritt: Test schreiben.

**134 AO-Wechselwirkung.** Keine Entscheidung nötig. `ao_for` ist unverändert und getestet; die Unabhängigkeit und `msaa4` fehlen. Erster Schritt: zwei Tests.

## Hinweise

- Die Standard-Schwellen stammen aus den Tickets; wo keine steht, ist es vermerkt.
- Kein Ticket wurde begonnen. Keine Datei außer diesem Memo und den Statuszeilen wurde geändert.
