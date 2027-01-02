# OPTS acoustics and audio vision

Status: discussion draft, 2027-01-02. Owner-confirmed direction: comprehensive, physically oriented and extensible acoustics beyond situational playback of prerecorded sounds. Technical details are proposals, not accepted ADRs.

## Acoustic model

Separate sound generation, propagation, material absorption and reflection, room acoustics, portal transmission and listener position. Support recorded samples and procedural sound sources driven by vehicle and world state. Model distance, direction, Doppler effects, occlusion, insulation and reverberation with documented approximations. Include vehicle powertrains, brakes, road and rail surfaces, weather, announcements and operational communications. Extend existing portal-acoustics concepts rather than introducing competing abstractions without review.

## Authoring and extensibility

Expose acoustic materials, source definitions, room and portal metadata and dynamic sound parameters through the native kit, Blender integration, Creator CLI and supported Anima interfaces. Allow mod-defined acoustic behavior and reusable sound packages. Preserve asset licensing and localization of announcements. Validate dependencies, units and resource budgets.

## Runtime and accessibility

Separate audio output quality from authoritative traffic simulation. Support adaptive acoustic detail, spatial audio and platform-specific fallback paths. Preserve offline and headless execution without audio devices. Provide captions and visual alternatives for relevant operational cues. Avoid promising full wave-equation simulation or universal hardware support.

## Proposed validation

Compare vehicle sound under varying load, open and closed doors, interior and exterior listener positions and tunnel versus open-road environments. Verify portal transitions, mod-defined sound sources, audio accessibility, bounded performance and headless independence. Review existing audio, portal and Anima architecture before selecting algorithms. No implementation or CI validation is claimed.
