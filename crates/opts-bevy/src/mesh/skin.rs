//! Skinning tables of `.o3d` meshes: per-vertex joints and weights from the bone-weight chunk
//! (M-0177 S9a and S9b).

use std::collections::HashSet;

use opts_importer::mesh_o3d::bone_influences_from;
use opts_model::{BoneInfluenceRecord, O3dRecord};

/// The first positive weight of each vertex among one bone's chunk entries. The chunk repeats a
/// (vertex, weight) pair once per face corner; the repeats are identical, so only the first counts.
pub(crate) fn first_positive_entries(entries: &[(u16, f32)]) -> Vec<(u16, f32)> {
    let mut seen = HashSet::new();
    entries
        .iter()
        .copied()
        .filter(|&(vertex, weight)| weight > 0.0 && seen.insert(vertex))
        .collect()
}

/// Per-vertex skinning table `(joint indices, weights)` of an `.o3d` record, from its bone-weight
/// chunk, with joint indices following the bone order of the chunk. Each vertex keeps its four
/// strongest influences, normalised to sum to 1; vertices without influence bind fully to joint 0.
/// `None` when the record has no bone-weight chunk.
#[must_use]
pub fn skin_table_record_slots(
    o: &O3dRecord,
    slots: Option<&[(String, u16)]>,
) -> Option<Vec<([u16; 4], [f32; 4])>> {
    let bones = bone_influences_from(o)?;
    Some(skin_from_bones(o.vertices.len(), &bones, slots))
}

/// The table itself: each bone's entries land on its joint, then each vertex keeps its four
/// strongest influences normalised to sum to 1.
fn skin_from_bones(
    vertex_count: usize,
    bones: &[BoneInfluenceRecord],
    slots: Option<&[(String, u16)]>,
) -> Vec<([u16; 4], [f32; 4])> {
    let extra = slots.map_or(0, |s| s.iter().map(|b| b.1 + 1).max().unwrap_or(0));
    // Human meshes use the 13 canonical bones; index them in a fixed order so one skeleton
    // fits every character regardless of the order in the file. Other skinned meshes
    // (articulation bellows) keep the order of the chunk.
    let human = bones
        .iter()
        .all(|b| crate::human::HUMAN_BONES.contains(&b.name.as_str()));
    let mut per_vertex: Vec<Vec<(u16, f32)>> = vec![Vec::new(); vertex_count];
    for (chunk_idx, bone) in bones.iter().enumerate() {
        let mapped = slots.map(|s| {
            s.iter()
                .find(|(n, _)| n.eq_ignore_ascii_case(&bone.name))
                .map_or(usize::from(extra), |(_, i)| usize::from(*i))
        });
        let bone_idx = if let Some(i) = mapped {
            i
        } else if human {
            crate::human::HUMAN_BONES
                .iter()
                .position(|n| *n == bone.name)
                .unwrap_or(chunk_idx)
        } else {
            chunk_idx
        };
        let Ok(joint) = u16::try_from(bone_idx) else {
            continue;
        };
        // The chunk repeats a (vertex, weight) pair once per face corner; the repeats are
        // identical, so only the first positive entry of each vertex counts for this bone.
        for (vertex, weight) in first_positive_entries(&bone.entries) {
            if let Some(list) = per_vertex.get_mut(vertex as usize) {
                list.push((joint, weight));
            }
        }
    }
    per_vertex
        .into_iter()
        .map(|mut list| {
            list.sort_by(|a, b| b.1.total_cmp(&a.1));
            list.truncate(4);
            let total: f32 = list.iter().map(|e| e.1).sum();
            let mut joints = [0u16; 4];
            let mut weights = [0f32; 4];
            if total > 0.0 {
                for (i, (j, w)) in list.iter().enumerate() {
                    joints[i] = *j;
                    weights[i] = w / total;
                }
            } else {
                weights[0] = 1.0;
            }
            (joints, weights)
        })
        .collect()
}
