# OPTS operators and transport markets vision

Status: discussion draft, 2027-01-02. Owner-confirmed direction: multiple autonomous transport operators, tenders, service contracts and economic competition. Technical details are proposals, not accepted ADRs.

## Institutional roles

Support composable roles for transport operators, authorities, transport associations, infrastructure managers, subcontractors and suppliers. Regional and historical profiles define applicable market structures, including public monopolies, regulated contracting and competitive markets. Competition is not mandatory in every scenario.

## Autonomous operations

Operators should manage service delivery, fleet procurement, staffing, maintenance, budgets and bids using actual simulation data and documented decision policies. Support player-managed and autonomous operators in the same world, including headless execution. Integrate passenger demand, schedules, disruptions, accessibility, infrastructure capacity and energy costs. Avoid requiring a complete macroeconomic or personal-finance simulation.

## Contracts and markets

Propose extensible tender specifications, eligibility, evaluation criteria, service obligations, compensation, subsidies, penalties, contract periods and renewal rules. Support cooperation, subcontracting and integrated fares where authored rules allow. Record accounting events and decision provenance. Use regional and historical rules rather than assuming a single legal framework. Expose creator-defined policies through documented data contracts and supported Anima interfaces.

## Proposed validation

Demonstrate two autonomous operators bidding for a service contract, operating awarded services and accounting for costs and revenue. Compare a public monopoly scenario with a competitive scenario. Verify service obligations, capacity constraints, player takeover, persistence, replay and headless execution. Review existing economy, scheduling and scripting architecture before specifying APIs. No implementation or CI validation is claimed.
