//! The mesh entities of an object: the mesh rules, the animations and the parts under each mesh.

use super::*;
use opts_model::MeshRef;

pub(super) struct MeshBuildArgs<'a, 'w, 's> {
    pub(super) commands: &'a mut Commands<'w, 's>,
    pub(super) root: Entity,
    pub(super) parent: Entity,
    pub(super) sco: &'a SceneryRecord,
    pub(super) index: usize,
    pub(super) parts: &'a [ModelPart],
    pub(super) engine: Option<&'a mut ScriptEngine>,
    pub(super) rt: &'a mut SceneryObjectRuntime,
}

/// The `[visible]` rule of a mesh as the (variable, value) pair the mesh rule reads.
fn visibility_pairs(def: &MeshRef) -> Vec<(String, f32)> {
    def.visible
        .as_ref()
        .map(|v| (v.variable.clone(), v.expected_value))
        .into_iter()
        .collect()
}

/// Builds the mesh entities of `[mesh]` number `i` under `parent`; returns the rule entity.
pub(super) fn build_mesh(mut args: MeshBuildArgs<'_, '_, '_>) {
    let def = &args.sco.meshes[args.index];
    // The mesh's own pivot with its matrix rotation: the vehicle rule (`origin_from_mesh` turns
    // about the frame of the file's matrix, not about the plain axes).
    let pivot = args.parts.iter().find_map(|p| p.pivot);
    let steps: Vec<_> = def
        .animations
        .iter()
        .flat_map(|a| anim_steps_with(a, if a.origin_from_mesh { pivot } else { None }))
        .collect();
    tracing::debug!(
        root = ?args.root,
        mesh = args.index,
        name = ?args.sco.friendly_name,
        origin = ?pivot.map(|p| p.origin),
        rows = ?pivot.map(|p| p.rows),
        variables = ?steps.iter().map(|s| s.variable.as_str()).collect::<Vec<_>>(),
        "scenery mesh animation pivot"
    );
    let visible = visibility_pairs(def);
    let holder = if steps.is_empty() && visible.is_empty() {
        args.parent
    } else {
        let vars = steps
            .iter()
            .map(|s| s.variable.as_str())
            .chain(visible.iter().map(|v| v.0.as_str()))
            .map(|n| resolve(n, args.engine.as_deref_mut()))
            .collect();
        let rule = SceneryMeshRule {
            anim: MeshAnimation {
                owner: args.root,
                steps,
                visible,
                shown: Vec::new(),
            },
            vars,
            last_target: Vec::new(),
        };
        let e = args
            .commands
            .spawn((
                Transform::default(),
                Visibility::Inherited,
                rule,
                Name::new(format!("Mesh_{}", args.index)),
            ))
            .id();
        args.commands.entity(args.parent).add_child(e);
        args.rt.meshes.push(e);
        e
    };
    let spawned = attach_model_parts(args.commands, holder, args.parts, &def.file);
    super::super::bind_alpha_scale(args.commands, &spawned, args.parts);
    // `[mouseevent]`: a click on the mesh raises the trigger (the tongue of rail points).
    let click = def
        .mouse_event
        .as_deref()
        .map(str::trim)
        .filter(|t| !t.is_empty());
    for (e, part) in spawned.into_iter().zip(args.parts) {
        if let Some(trigger) = click {
            args.commands
                .entity(e)
                .insert(crate::vehicle_triggers::SceneryMouseTrigger {
                    owner: args.root,
                    trigger: trigger.to_owned(),
                });
        }
        if let Some(var) = &part.light_variable {
            let in_place = var.eq_ignore_ascii_case(NIGHT_VARIABLE);
            args.commands.entity(e).insert(SceneryLightMap {
                var: resolve(var, args.engine.as_deref_mut()),
                in_place,
                applied: f32::NAN,
            });
            args.rt.light_maps.push(e);
        }
    }
}
