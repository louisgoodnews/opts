# OPTS cross-platform vision

Status: discussion draft, 2027-01-02. Owner-confirmed direction: Linux, Windows and macOS are equal desktop targets; native headless operation is a primary capability; mobile and browser support are secondary long-term options, and VR is optional. Technical details are proposals, not accepted ADRs.

## Platform strategy

Keep authoritative simulation logic independent of platform-specific rendering, audio, input and windowing. Preserve native offline operation and headless execution without a GPU. Consider x86-64 and ARM64 support, subject to dependency and hardware verification. Mobile, browser and VR capabilities are not immediate delivery commitments. Equal desktop status does not imply identical performance or immediate feature availability.

## Content portability

Prefer portable maps, vehicles, Anima scripts, localization packs, profiles and versioned saves. Use platform-neutral identifiers and paths, explicit encodings and units, and validate case sensitivity and filesystem differences. Trusted native extensions may require target-specific binaries and compatibility declarations. Document replay and numerical reproducibility limits rather than promising bitwise equivalence.

## Quality and delivery

Review current Bevy, Rust, graphics, audio, input and packaging dependencies and existing local CI. Propose target-specific builds, native runtime smoke tests, headless regression tests, portable content fixtures and documented hardware requirements. Cross-compilation or lint checks alone do not establish native runtime support. Record unavailable hardware and test coverage gaps explicitly. Evaluate platform-specific distribution and accessibility requirements before committing to packaging mechanisms.

## Proposed validation

Load the same content and run a representative bus scenario on all three desktop platforms. Verify portable saves, localization, input and headless execution, with defined simulation invariants and documented differences. Measure performance on representative hardware. No implementation or CI validation is claimed.
