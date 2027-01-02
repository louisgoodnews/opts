# OPTS internationalization and regional rules

Status: discussion draft, 2027-01-02. Owner-confirmed direction: regional rules are mod-extensible and OPTS should support all possible human languages. Technical details below are proposals, not accepted ADRs.

## Regional simulation

Separate regional simulation rules from player language preferences. Regional profiles should compose with historical eras and World Profiles. Cover road handedness, traffic rules, rail signals, operating regulations, currencies, tariffs, calendars, holidays, school schedules and regional content conventions. Prefer declarative rules and use Anima for supported custom behavior. Validate conflicts and cross-region transitions; do not assume one national rule set applies to an entire world.

## Language architecture

Design for arbitrary human written languages and community-contributed language packs rather than a hard-coded language list. Use Unicode, BCP 47 language tags, locale-aware formatting, plural/select messages, bidirectional layout, complex-script shaping, grapheme-aware editing, font fallback and appropriate line breaking. Support input methods, scalable layouts, and accessibility. Evaluate existing UI and rendering capabilities before selecting libraries. Distinguish technical script support from actual translation coverage; no promise of complete translations or fonts for every language.

Use stable localization keys, structured parameters, explicit fallback chains and diagnostics for missing translations. Avoid concatenating translated fragments. Keep canonical identifiers and simulation units independent of display language. Support mod-specific localization namespaces and independently distributed language packs via the proposed Hub. Preserve font and translation licenses.

## Independent language contexts

Propose separate preferences for UI language, regional world language, vehicle displays and announcements, and optional subtitles. Maps may contain multiple languages and scripts simultaneously. Preserve authored place names and signage; optional translations or transliterations should not silently replace authentic content. Audio and speech support depend on available recordings or compatible speech engines; do not assume universal speech synthesis or recognition.

## Proposed validation

Audit existing localization, UI, text rendering and scripting interfaces. Test Latin, Arabic RTL, Indic shaping, CJK, mixed-direction text, long translations and missing glyphs. Demonstrate a community language pack without recompiling OPTS and two regional rule sets with different traffic conventions. Test historical and regional profile composition. No implementation or CI validation is claimed.
