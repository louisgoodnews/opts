#!/usr/bin/env python3
"""Blender side of the bench kit (OPTS-208, step 2): builds the bench with bpy and exports one .glb.

This is the only module that imports bpy. It runs inside Blender's bundled Python, started by
bench.py (`blender -b --factory-startup --python sdk/kits/bench.py -- --spec ... --out ...`).
bench.py imports it lazily, so the rest of the kit runs without Blender.

The exporter options below are the Blender 4.x glTF operator properties as recalled from the
manual. They are not verified on a real install: that is the open Blender run in the hand-back.
"""
from pathlib import Path

import bpy  # Blender only; bench.py catches the ImportError when Blender is absent

import bench_geom

BASE_COLOUR = (0.45, 0.30, 0.15, 1.0)  # placeholder colour, not a design value


def _reset_scene():
    """Start from an empty factory scene, so no default object reaches the export."""
    bpy.ops.wm.read_factory_settings(use_empty=True)


def _material(name):
    """Return one material with the placeholder colour on its Principled BSDF node."""
    material = bpy.data.materials.new(name)
    material.use_nodes = True
    bsdf = next(node for node in material.node_tree.nodes if node.type == "BSDF_PRINCIPLED")
    bsdf.inputs["Base Color"].default_value = BASE_COLOUR
    return material


def _add_box(name, lo, hi, material):
    """Link one box, in Blender axes, to the scene with the material."""
    mesh = bpy.data.meshes.new(name)
    vertices = bench_geom.to_blender_axes(bench_geom.box_vertices(lo, hi))
    mesh.from_pydata(vertices, [], bench_geom.box_faces())
    mesh.update()
    mesh.materials.append(material)
    bpy.context.scene.collection.objects.link(bpy.data.objects.new(name, mesh))


def export_glb(spec, out_path):
    """Build the bench from a valid spec and write it to `out_path` as a binary glTF (.glb)."""
    _reset_scene()
    material = _material(spec["material"])
    for part_name, lo, hi in bench_geom.parts(spec):
        _add_box(bench_geom.object_name(part_name), lo, hi, material)
    out = Path(out_path)
    out.parent.mkdir(parents=True, exist_ok=True)
    bpy.ops.export_scene.gltf(
        filepath=str(out),
        export_format="GLB",
        use_selection=False,
        export_yup=True,
        export_apply=False,
        export_extras=False,
        export_cameras=False,
        export_lights=False,
        export_animations=False,
    )
