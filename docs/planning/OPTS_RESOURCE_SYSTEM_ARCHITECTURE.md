# OPTS resource system architecture

Status: discussion draft, 2027-01-02. Owner-confirmed direction: shared extensible resource system for physical, material and economic resources. Implementation details are proposals, not accepted ADRs.

## Resource contracts

Provide reusable typed contracts for quantities, inventories, capacities, availability, production, consumption and transfers where justified. Support energy, fuels, fluids, gases, spare parts and economic resources. Preserve dimensional safety and domain-specific semantics. Pressure and temperature are state variables, not resource quantities. Physical conservation, losses, conversion efficiencies, financial double-entry accounting and monetary precision remain responsibilities of appropriate domain models; do not impose one universal solver or ledger. Personal finance remains outside the confirmed career scope.

## Integration and authority

Integrate typed network ports, entity components, spatial references, scheduler, service and type registries, module permissions and hybrid event sourcing. Each resource field has one canonical authority. Continuous flows use authoritative numerical state and checkpoints; discrete transactions may use durable events. Define consistent transfer boundaries, reservations, failure handling and cross-domain coupling. Actual metered consumption may drive operator costs through explicit tariff and accounting rules. Support mod-defined resource types and authorized Anima/Creator/Connect discovery without arbitrary balance mutation.

## Proposed validation

Inventory existing fuel, energy, pneumatic, inventory and economy implementations before selecting crate boundaries. Demonstrate charging an electric vehicle from a constrained supply and accounting for metered consumption. Test unit incompatibility, capacity limits, conservation with declared losses, failed transfers, duplicate transaction prevention, save/load, permissions and headless replay. Benchmark continuous flow and discrete inventory workloads. No implementation or CI validation is claimed.
