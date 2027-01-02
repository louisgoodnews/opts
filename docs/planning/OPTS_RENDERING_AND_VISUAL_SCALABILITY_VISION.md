# OPTS rendering and visual scalability vision

Status: discussion draft, 2027-01-02. Owner-confirmed direction: support both stylized and photorealistic content without prescribing a uniform visual style. Technical details are proposals, not accepted ADRs.

## Visual freedom and realism

Separate simulation realism from visual fidelity. Content creators choose artistic style, geometry and materials. Preserve functional semantics, collision and vehicle behavior independently of visual detail. Support reusable material and style kits through native authoring and Blender integration. Do not require photorealistic assets.

## Rendering and scalability

Propose physically based materials, dynamic lighting and shadows, authored and generated LOD, instancing, visibility culling, texture and geometry streaming, configurable rendering quality and optional advanced techniques such as ray tracing where supported. Maintain fallback paths and avoid mandatory high-end GPU features. Keep visual quality settings independent of simulation fidelity and time acceleration. Headless execution must not require rendering or a GPU.

## Extensibility and portability

Provide documented material and shader extension contracts subject to compatibility, security and resource constraints. Validate asset budgets and dependencies through Creator tooling. Preserve cross-platform content portability and document renderer capability differences. Review existing Bevy rendering, asset streaming, importer and performance architecture before selecting implementation mechanisms.

## Proposed validation

Demonstrate stylized and realistic assets sharing equivalent functional simulation behavior. Test LOD transitions, streaming, material fallbacks, graphics presets and headless execution. Benchmark representative dense urban scenes on supported desktop hardware and document limitations. No implementation or CI validation is claimed.
