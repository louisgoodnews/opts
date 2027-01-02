# OPTS Connect and hardware integration vision

Status: discussion draft, 2027-01-02. Owner-confirmed direction: native external extensibility for hardware, telemetry, displays, applications, mobile devices, AI agents and simulator cockpits. OPTS Connect is a proposed working name; technical contracts are proposals, not accepted ADRs.

## Integration boundaries

Distinguish the content-authoring CLI, runtime integration protocol and Anima behavior interfaces. Reuse shared schemas and capability descriptions where appropriate. Support external driving desks, wheels, pedals, microcontrollers, passenger displays, dispatch applications and automated testing agents. Preserve local offline operation without mandatory first-party servers.

## Proposed runtime protocol

Provide documented versioned capability discovery, typed commands, state snapshots and telemetry subscriptions with explicit units, timestamps and stable identifiers. Expose mod-defined capabilities through supported extension contracts. Route external commands through the same authoritative simulation and vehicle interfaces as normal controls; preserve safety interlocks and scenario rules. Support configurable sampling, backpressure, reconnect and diagnostics. Evaluate existing input, telemetry and scripting implementations before choosing transport or serialization technologies.

## Security and multiplayer

Default to local access, require explicit authorization for remote clients, distinguish read-only telemetry from control and administrative permissions, and enforce host authority in multiplayer. Propose scoped credentials, revocation, rate limits and safe handling of disconnects. Do not expose arbitrary host execution or unrestricted script evaluation. No mandatory cloud service or first-party relay.

## Proposed validation

Demonstrate an external dashboard, physical input device and automated test client using documented capabilities. Verify identical vehicle behavior for native and external controls, permission enforcement, reconnect, offline operation and mod-defined telemetry. Test compatibility and bounded resource usage. No implementation or CI validation is claimed.
