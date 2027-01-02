# OPTS buildings and interiors vision

Status: discussion draft, 2027-01-02. Owner-confirmed direction: support decorative buildings, functional buildings and fully explorable interiors, with detail chosen by content creators; author interiors using the native construction kit, Blender and Anima. Technical details are proposals, not accepted ADRs.

## Building composition

Prefer composable capabilities over rigid building classes. Separate geometry, semantic use, entrances, navigation, capacity, opening hours, interaction, accessibility and supported Anima behavior. Permit mixed-detail buildings, such as a walkable station concourse with abstract office spaces. Functional destinations need not have modeled interiors. Decorative objects need not generate travel demand. Anonymous schedule-driven NPCs use functional destinations and authored access points.

## Interior simulation

Support authored rooms, doors, stairs, lifts, platforms and interactive objects. Propose connected interior/exterior navigation, explicit access permissions, collision, lighting, portal acoustics and persistent functional state. Respect historical and regional profiles and accessible journey constraints. Do not require universal interior coverage or automatic generation of missing interiors. Use adaptive fidelity while preserving relevant occupancy and functional state.

## Authoring

Expose reusable semantic building components and assemblies through the native kit, Blender integration and shared human/agent CLI. Use supported Anima interfaces for custom functionality. Validate geometry, navigation connectivity, entrances, accessibility, capacities and dependencies. Review existing architecture before specifying APIs.

## Proposed validation

Demonstrate decorative, functional and explorable buildings on one map, including a mixed-detail station, NPC trips to abstract destinations and player navigation through authored interiors. Verify persistence, accessibility and fidelity transitions. No implementation or CI validation is claimed.
