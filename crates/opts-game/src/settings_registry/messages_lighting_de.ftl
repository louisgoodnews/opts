# Lichtqualität (Abschnitt der Grafikseite, der Automatikmodus und die Zeile der Umgebungsseite).

set-light-section = Lichtqualität
set-light-section-note = Lichtstrahlen, Lichtkegel, Spiegel, Spiegelungen und Bloom. Im Automatikmodus senkt OPTS diese Stufe für Stufe, wenn die Bildrate sinkt, und erhöht sie wieder, wenn Spielraum da ist.
set-light-auto-note = Automatisch, Stufe { $level } ({ $name }): Die Regler unten zeigen, was gerade gilt. Wähle Benutzerdefiniert, um sie selbst einzustellen.
set-light-auto-disabled = Das entscheidet der Automatikmodus. Stelle den Modus der Lichtqualität auf Benutzerdefiniert, um es zu ändern.
set-light-level-0 = voll
set-light-level-1 = weniger Kegel
set-light-level-2 = nur Scheinwerfer
set-light-level-3 = Kegel aus
set-light-level-4 = nur Sonnenstrahlen
set-light-level-5 = Volumetrik aus

set-light-mode = Modus der Lichtqualität
set-light-mode-desc = Automatisch: OPTS wählt die Lichtstufe anhand der gemessenen Bildzeit. Benutzerdefiniert: Du wählst jeden Effekt selbst, nichts ändert sich von allein. Beim Wechsel zu Benutzerdefiniert bleibt die erreichte Stufe als Ausgangswert; zurück zu Automatisch beginnt wieder bei der vollsten Stufe.
set-opt-lightmode-automatic = Automatisch
set-opt-lightmode-custom = Benutzerdefiniert

set-light-shafts = Sonnenstrahlen
set-light-shafts-desc = Lichtstrahlen in der Luft (volumetrischer Nebel). Die Qualität ist die Zahl der Schritte je Strahl: niedrig 8, mittel 16, hoch 32, Ultra 64. Aus zeichnet keine und kostet nichts.
set-opt-shafts-off = Aus
set-opt-shafts-low = Niedrig (8)
set-opt-shafts-medium = Mittel (16)
set-opt-shafts-high = Hoch (32)
set-opt-shafts-ultra = Ultra (64 Schritte)

set-light-night-shafts = Strahlen bei Nacht
set-light-night-shafts-desc = Zeichnet Lichtstrahlen auch nachts, beleuchtet vom Mond. Kostet nachts mehr wegen der vielen Lampen.
set-light-lantern-cones = Kegel von Straßenlaternen
set-light-lantern-cones-desc = Sichtbare Lichtkegel unter Straßenlaternen und anderen Leuchten.
set-light-headlight-cones = Kegel von Scheinwerfern
set-light-headlight-cones-desc = Sichtbare Lichtkegel vor den Scheinwerfern von Fahrzeugen.
set-light-cone-cap = Höchstzahl Lichtkegel
set-light-cone-cap-desc = Wie viele Lichtkegel höchstens gleichzeitig gezeichnet werden, von 0 bis 96. Die nächsten bleiben erhalten.
set-light-cone-depth-fade = Weiche Kegelränder
set-light-cone-depth-fade-desc = Kegel blenden dort aus, wo sie auf Wände und Boden treffen, statt sie zu durchschneiden. Braucht einen zusätzlichen Tiefendurchgang und kostet Bildzeit.
set-mirror-count = Spiegel
set-mirror-count-desc = Wie viele Spiegelbilder je Aktualisierung gezeichnet werden, 0 bis 2. Jeder Spiegel im Blickfeld zeigt ein Live-Bild; sind mehr Spiegel zu sehen, kommen sie abwechselnd dran. Jedes Bild zeichnet die Szene noch einmal. 0 zeigt das feste Spiegelbild des Fahrzeugs.
set-mirror-rate = Aktualisierung der Spiegel
set-mirror-rate-desc = Wie oft die Spiegelbilder aktualisiert werden: jedes Bild, jedes 2. oder jedes 4. Bild. Seltener ist günstiger.
set-opt-mirror-rate-1 = Jedes Bild
set-opt-mirror-rate-2 = Jedes 2. Bild
set-opt-mirror-rate-4 = Jedes 4. Bild
set-glass-reflections = Himmel im Glas
set-glass-reflections-desc = Fenster und anderes Glas spiegeln den Himmel.
set-bloom = Bloom
set-bloom-desc = Ein weicher Schein um sehr helle Lichter. Er braucht die HDR-Darstellung: ist sie aus, wird kein Bloom gezeichnet.
set-opt-bloom-off = Aus
set-opt-bloom-low = Niedrig
set-opt-bloom-natural = Natürlich
set-opt-bloom-high = Hoch
set-light-governor-fps = Zielbildrate der Automatik
set-light-governor-fps-desc = Die Bildrate, die die automatische Lichtqualität zu halten versucht. Ohne vertikale Synchronisation ist sie die Vorgabe; mit ihr gilt das Bildintervall deines Bildschirms oder diese Rate, falls sie niedriger ist. Verpasst das Spiel sie deutlich, sinkt die Qualität schrittweise; nach einer Weile ohne verpasste Bilder steigt sie wieder.
set-light-governor-disabled = Nur im Automatikmodus. Stelle den Modus der Lichtqualität auf Automatisch, um es zu ändern.

env-light-quality = Lichtqualität
env-light-automatic = Automatisch (Stufe { $level }: { $name })
env-light-custom = Benutzerdefiniert

set-overlays = Fenster- und Karosserie-Overlays
set-overlays-desc = Schmutz, Regen auf den Scheiben und Beschlag an Fahrzeugen. Aus zeichnet keines davon und kostet nichts. Einfach zeichnet nur die Fenster-Overlays. Voll zeichnet beides. Eine höhere Stufe gilt für Fahrzeuge, die danach geladen werden.
set-opt-overlays-off = Aus
set-opt-overlays-simple = Einfach (Fenster)
set-opt-overlays-full = Voll

set-exhaust = Motorabgas
set-exhaust-desc = Die Abgasfahne des Fahrzeugs, das du fährst: Stöße aus dem Motorheck beim Kaltstart und bei starkem Gas. Aus zeichnet keine und kostet nichts. Ein zeichnet die Fahne innerhalb der Obergrenze unten.
set-opt-exhaust-off = Aus
set-opt-exhaust-on = Ein
set-exhaust-particles = Meiste Abgasstöße
set-exhaust-particles-desc = Wie viele Abgasstöße gleichzeitig existieren dürfen, von 4 bis 48. Der Erzeuger wartet, wenn die Obergrenze erreicht ist; ein niedriger Wert kostet weniger und zeigt eine dünnere Fahne.
set-aa = Kantenglättung
set-aa-desc = Glättet gezackte Kanten. Aus zeichnet die rohen Kanten, MSAA 4x mittelt sie über mehrere Abtastwerte, SMAA glättet nach dem Zeichnen (ohne Mehrfachabtastung).
set-opt-aa-off = Aus
set-opt-aa-msaa4 = MSAA 4-fach
set-opt-aa-smaa = SMAA
set-ao = Umgebungsverdeckung
set-ao-desc = Dunkelt Ritzen und Kontaktflächen ab, etwa unter dem Bus und im Innenraum. Braucht Kantenglättung Aus oder SMAA; mit MSAA 4x ohne Wirkung.
set-opt-ao-off = Aus
set-opt-ao-on = Ein
set-material-model = Materialmodell
set-material-model-desc = Wie OMSI-Materialien auf Glanz und Spiegelung abgebildet werden. Legacy behält das Bild früherer Versionen bei; Audited macht Materialien ohne Glanzfarbe matt. Wirkt ab dem nächsten Laden der Karte.
set-opt-matmodel-legacy = Legacy
set-opt-matmodel-audited = Audited
