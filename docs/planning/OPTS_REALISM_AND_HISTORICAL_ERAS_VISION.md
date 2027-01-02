# OPTS realism and historical eras

Status: discussion draft, 2027-01-02. Owner-confirmed direction; technical contracts below are proposals, not accepted ADRs.

## Realism first

Realism is the unconditional default design target, not a difficulty preset. Document approximations and technical limits. Inspired by The Bus, allow simplified vehicle controls selected at scenario start, with realistic controls as default. Propose implementing assistance through the same vehicle commands and Anima interfaces rather than separate physics or bypassed technical prerequisites. Whether a selection can later be changed remains to be specified.

## Historical eras

Support historical eras natively, including temporal validity of maps and vehicles. Propose extending metadata to timetables, infrastructure, rules, currencies, materials and other relevant content. World Profiles should resolve both spatial and temporal alternatives. Validate compatibility against scenario date; distinguish historical availability from technical compatibility and allow explicitly authored fictional scenarios. Historical rules and economic assumptions should be data-driven and extensible. Use shared world time with explicit local calendar/time-zone handling. Do not assume that advancing time automatically reconstructs a city or upgrades its infrastructure.

## City development boundary

Authored maps remain the foundation. Autonomous procedural city growth is a deferred optional research/extension topic, not a core roadmap commitment. Dynamic use of existing infrastructure is distinct from structural edits. Future authoring tools or external agents could propose validated map revisions using regional kits and explicit constraints, subject to creator approval. No procedural filling of unmapped gaps between OPTS World regions.

## Proposed validation

Demonstrate realistic and assisted controls on the same vehicle simulation; demonstrate two historical variants of a map selected by profile and scenario date; detect incompatible historical dependencies without silently replacing authored content. Review existing profile, content and scripting interfaces before specifying implementation. No implementation or CI validation is claimed.
