# Canonical simulation event infrastructure — intake proposal

Status: proposed, not accepted. 2027-01-02. Baseline master e8f303a52022af9f0111392b8ec832fedd3ebbdc. Related OPTS-365–368, M-0118, M-0102, M-0098, M-0115, ADR-0005, ADR-0061 and decisions 0070/0071.

## Proposed milestone

Title: Canonical simulation event infrastructure. Candidate placement: Phase 11, subject to owner intake review. No numeric ID reserved: master currently reaches M-0210; concurrent branches have not been checked. Scope: OPTS-365 reconciliation and OPTS-366 first traffic event slice. Dependencies: reviewed event contract and existing traffic core. M-0118 remains research-only; its unresolved OMSI experiments do not block synthetic native traffic tests. Existing consumers retain their own milestones. Anima and replay follow under their respective milestones, not this first slice.

Deliverables: reviewed ADR, explicit event identity and ordering scope, single publication owner, immutable fan-out, synthetic headless and adapter regression tests, bounded retention policy, diagnostics, documentation and local CI. Out of scope: global scheduler migration, full OMSI trigger migration, durable replay, Anima syntax, dynamic plugins, persistent world identity overhaul.

## Draft ADR: canonical public event contract

Context: existing M-0118 design proposes a per-world Bevy log ordered by frame; native traffic already produces typed facts with a destructive drain. Platform vision requires headless operation and multiple independent consumers.

Decision proposed: domain systems own authoritative state. Publish facts only after completed transitions through a single logical publication owner. Public records carry typed payload, schema identity/version, session/world scope, source identity and ordered simulation provenance. First slice uses explicit local substep/sequence and session-local identities; no claim of global tick or persistent identity until scheduler and world contracts exist. Readers cannot remove another reader's records. Retention and overflow are explicit; authoritative facts must not silently disappear. Internal presentation/infrastructure channels may remain. Commands request changes and are not success facts. Delivery cannot recursively mutate authoritative state in the first slice.

Placement: evaluate existing pure traffic/simulation crates and dependency graph; no new crate or boundary change authorized by this proposal. Bevy adapter is downstream. Preserve existing scheduled/incident consumer timing. Alternatives rejected provisionally: Bevy-only public bus (headless coupling), independent public buses (competing contracts), universal event sourcing (continuous state mismatch). Consequences: explicit adapter and ordering tests, bounded retention and lifecycle responsibilities, later reconciliation with Anima manifest and replay offsets.

## Readiness gates

- Independent P-003 review of this proposal and OPTS-365/366 evidence.
- Verify numeric milestone and ticket allocations across active branches; allocate milestone and update canonical roadmap, phase page, ticket frontmatter and generated views using repository scripts.
- Review ADR placement and exact crate dependency direction; assign ADR identifier only after checking allocations.
- Run planning generate/check, roadmap copy/audit and exact-head strict local CI. No generated files manually edited.
- Only then mark OPTS-365 done if all its criteria are met and OPTS-366 ready. Regression tests must fail on parent and pass after implementation.

This proposal does not reserve identifiers, change ticket status, approve an ADR or claim any executed checks.
