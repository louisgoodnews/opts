# OPTS player roles and perspectives vision

Status: discussion draft, 2027-01-02. Owner-confirmed direction: free switching between roles, vehicles and perspectives in sandbox mode, with scenario and career modes permitted to impose restrictions. Technical details are proposals, not accepted ADRs.

## Independent dimensions

Separate player role, camera perspective and controlled entity. Support driver, passenger, pedestrian, dispatcher and operator roles, first-person, third-person, free camera and management views. Permit mod-defined roles and perspectives through documented extension contracts. The world continues independently of the player's current role.

## Game modes

Use one authoritative realistic world simulation for sandbox, scenario and career modes. Sandbox permits free role, vehicle and perspective switching; scenario and career rules may restrict transitions, objectives and interventions. Preserve the previously agreed scenario-start selection of vehicle control assistance. Do not equate role changes with simulation fidelity changes.

## Control transitions

Propose explicit possession and release contracts, capability discovery, validation of available entities, safe AI handover where supported, and persistence of vehicle and operational state. Prevent simultaneous conflicting control. Distinguish camera observation from physical presence and teleportation; respect disconnected map boundaries and authored access rules. In multiplayer enforce host authority and role permissions. Preserve accessibility preferences across transitions.

## Proposed validation

Demonstrate switching from operator management to vehicle driving, passenger travel and pedestrian exploration in one persistent world. Verify safe control handover, camera independence, scenario restrictions, career rules, persistence and multiplayer authorization. Review existing player, camera, input and AI interfaces before specifying implementation. No implementation or CI validation is claimed.
