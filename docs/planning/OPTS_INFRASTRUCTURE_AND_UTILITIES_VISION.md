# OPTS infrastructure and utilities vision

Status: discussion draft, 2027-01-02. Owner-confirmed direction: the modular technical component kit is reusable across vehicles, buildings and urban infrastructure; creators may model utility networks in detail when desired, without requiring complete city-wide utility models. Technical details are proposals, not accepted ADRs.

## Shared technical components

Extend the technical systems vision to electricity, traction power, charging, fuel, water, communications and traffic control infrastructure. Reuse typed component ports, units, state and supported Anima behavior where appropriate. Public transport and its surrounding world remain the product focus.

## Network modeling and boundaries

Support abstract supply endpoints, partially modeled local networks and detailed authored networks. Define explicit boundary conditions, capacities, availability and resource accounting where applicable. Use domain-appropriate solvers and validate connectivity, units and constraints. Preserve meaningful state across fidelity transitions. Do not silently assume missing infrastructure is fully simulated or require creators to model every utility.

## Operational consequences

Connect actual dependencies to vehicle charging, traction power, lifts, passenger information, signals, depots and other relevant consumers. Model outages, overloads, maintenance and backup supplies according to authored configuration. Integrate with weather, events, dispatch, economics, accessibility and replay. Avoid assuming that every outage necessarily disables all connected equipment.

## Authoring and validation

Expose network components and connections through the native kit, Creator CLI, Blender-linked semantic content and supported Anima interfaces. Demonstrate a traction supply network with multiple consumers, an outage and backup behavior; compare detailed and abstract supply boundaries against documented invariants. Test persistence, headless execution and resource budgets. Review existing architecture before specifying APIs or algorithms. No implementation or CI validation is claimed.
