//! Placing an object's parts: flat static scenery, or the runtime hierarchy of a scripted object.

use super::*;

use opts_bevy::host_callbacks::stop_board::stop_board_callbacks;

impl WorldLoadJob {
    /// Whether an object is flat static scenery: no script, light, animation, visibility rule,
    /// LOD group or driven light map, and no tree that moves in the wind (M-0144), so it is only
    /// ever drawn at its placement (`needs_runtime` would be false and nothing changes its parts).
    pub(crate) fn is_flat_static(
        sco: &SceneryObject,
        mesh_parts: &[Vec<ModelPart>],
        template: Option<&Arc<ScriptTemplate>>,
    ) -> bool {
        template.is_none_or(|t| !t.has_scripts)
            && sco.sound.is_none()
            && !super::super::trees::is_mesh_tree(sco)
            && sco.lights.is_empty()
            && sco.meshes.iter().all(|m| {
                m.lod_threshold.is_none() && m.visible.is_none() && m.animations.is_empty()
            })
            && mesh_parts
                .iter()
                .flatten()
                .all(|p| p.light_variable.is_none())
    }

    /// Hangs a placed object's parts under `root`: flat as before, or as a runtime hierarchy
    /// when the object has LOD groups, rules, lights, light maps or scripts.
    pub(crate) fn finish_object(
        &mut self,
        commands: &mut Commands,
        (meshes, materials): (&mut Assets<Mesh>, &mut Assets<StandardMaterial>),
        root: Entity,
        (sco, obj): (&SceneryObject, &MapObjectInstance),
        mesh_parts: Vec<Vec<ModelPart>>,
        template: Option<Arc<ScriptTemplate>>,
    ) {
        self.scenery.dev_look.offer(&obj.sco_file, root);
        // The record the bevy spawn path reads, copied from the parsed object.
        let record = opts_importer::scenery::scenery_from_object(sco);
        commands
            .entity(root)
            .insert((opts_bevy::SceneryDrawRoot, Visibility::Inherited));
        // `[nomaplighting]`: recorded on the root (version 1 has no behaviour yet).
        if sco.no_map_lighting {
            commands.entity(root).insert(opts_bevy::NoMapLighting);
        }
        // A tree modelled as a mesh: its foliage moves in the wind (M-0144 phase C).
        if super::super::trees::is_mesh_tree(sco) {
            commands
                .entity(root)
                .insert(opts_bevy::tree_wind::MeshTreeRoot);
        }
        // `[maplight]` ground lights: markers the map light pool hands its point lights to.
        opts_bevy::scenery_runtime::spawn_map_lights(commands, root, &record);
        let board = if template.as_ref().is_some_and(|t| t.has_scripts) {
            self.stop_board_for(sco, obj)
        } else {
            None
        };
        let scripts = template.filter(|t| t.has_scripts).and_then(|t| {
            let mut engine = t.engine.lock().ok()?.fork();
            if let Some(b) = &board {
                engine.set_external_handler(stop_board_callbacks(b.clone()));
            }
            let mut scripts = SceneryScripts::new(
                engine,
                &t.string_names,
                &obj.string_vars,
                t.diagnostics.clone(),
            );
            if let Some(b) = &board {
                scripts.set_stop_clock(b.clock.clone());
            }
            Some(scripts)
        });
        let mut input = SceneryObjectInput {
            sco: &record,
            mesh_parts,
            scripts,
            signal: None,
        };
        if !needs_runtime(&input) {
            let parts: Vec<ModelPart> = input.mesh_parts.into_iter().flatten().collect();
            let spawned = attach_model_parts(commands, root, &parts, "Mesh");
            opts_bevy::bind_alpha_scale(commands, &spawned, &parts);
            return;
        }
        if input.scripts.is_some() {
            self.scenery.stats.scripted_objects += 1;
        }
        input.signal = self.signal_for(obj, sco);
        let mut assets = SceneryBuildAssets {
            meshes,
            materials,
            lights: &mut self.scenery.lights,
        };
        build_scenery_object(commands, root, input, &mut assets);
    }
}
