# OPTS geospatial import vision

Status: discussion draft, 2027-01-02. Owner-confirmed direction: native extensible geospatial import generating editable map foundations from real geographic data. Specific formats and technical workflows below are proposals, not accepted ADRs.

## Sources and interoperability

Evaluate OpenStreetMap, digital elevation models, GeoTIFF, CityGML, CityJSON, GeoJSON, GTFS, LAS/LAZ, Shapefile, GeoPackage and licensed imagery. Provide versioned importer extension contracts. Preserve source provenance, timestamps, licensing, attribution, coordinate reference systems, vertical datums and transformation accuracy. Do not assume publicly accessible data is freely redistributable.

## Editable map foundations

Normalize source features into native editable OPTS objects and semantic networks, including terrain, roads, rails, stops, buildings and functional destinations. Use the native modular kit, Blender integration, Creator CLI and supported Anima interfaces for refinement. Distinguish observed data from inferred geometry, default values and missing attributes. Provide diagnostics for topology, routing, grades, intersections, incompatible coordinates and missing operational semantics. Imported data is not automatically a playable or verified map.

## OPTS World integration

Support georeferencing, local coordinate transforms, profile-based overlap resolution and explicit validated connections between adjacent maps. Do not create traversable connections across unmapped gaps. Keep standalone and fictional maps supported. Geospatial generation is an authoring workflow, not autonomous city development.

## Proposed workflow and validation

Support reproducible import recipes, source snapshots where licensing permits, preview, incremental updates with conflict detection, and explicit approval before overwriting authored content or publishing. Expose equivalent operations to human and agent authoring workflows. Demonstrate a small real-world area with terrain, transport network, buildings and stops, then refine and validate it for simulation. Test coordinate accuracy, licensing metadata, edit preservation, routing and headless import. Review existing importers and world architecture before specifying APIs. No implementation or CI validation is claimed.
