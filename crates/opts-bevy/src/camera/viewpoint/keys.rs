//! The editor keys: the open and close keys, the arrows that adjust a row and the repeat of held keys.
//!
//! The keys of the editor are registry actions (`viewpoint_open`, `viewpoint_save`,
//! `viewpoint_scope`, `viewpoint_reset`); its arrows are the steering and second pedal actions.
//! Esc (cancel), Tab (the mirrors' key, which also saves here) and Enter on the numpad stay fixed.

use super::*;

/// Run condition: the viewpoint editor is not capturing the keyboard (driving and script keys
/// stand still while it is open).
#[must_use]
pub fn not_editing_viewpoint(state: Option<Res<ViewpointState>>) -> bool {
    !state.is_some_and(|s| s.editing)
}

const REPEAT_DELAY: f32 = 0.35;
const REPEAT_INTERVAL: f32 = 0.05;

/// The steering actions that adjust the selected row, with their direction.
const ADJUST_ACTIONS: [(&str, f32); 2] = [("steer_left", -1.0), ("steer_right", 1.0)];

/// Shift + Tab opens the editor in the driver's view (Tab saves and closes it); while it is open the arrows pick a row
/// and adjust it (Shift: ten steps), Enter saves, Esc cancels, Home resets to the vehicle's view.
///
/// Shift + Tab does nothing in other views, so it never steals a key there. Leaving the driver's view or
/// changing the sub camera cancels an open editor.
pub fn handle_viewpoint_keys(
    keys: Res<ButtonInput<KeyCode>>,
    action_keys: Option<Res<crate::action_keys::ActionKeys>>,
    time: Res<Time<Real>>,
    camera: Res<CameraState>,
    avail: Res<CameraAvailability>,
    mut state: ResMut<ViewpointState>,
    mut held: Local<(Option<&'static str>, f32)>,
) {
    let in_cockpit = camera.mode == CameraMode::Cockpit && avail.cockpit;
    if state.editing && (!in_cockpit || camera.sub_camera_index != state.camera_index) {
        state.cancel();
        return;
    }
    if !in_cockpit {
        return;
    }
    let reg = crate::action_keys::resolve(&action_keys);
    let shift = keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight);
    let open_pressed = reg.just_pressed(&keys, "viewpoint_open");
    // Plain Tab belongs to the virtual mirrors (`crate::mirrors`); inside the editor it saves.
    if keys.just_pressed(KeyCode::Tab) || open_pressed {
        if state.editing {
            state.save();
        } else if open_pressed {
            state.camera_index = camera.sub_camera_index;
            state.open();
        }
        return;
    }
    if !state.editing {
        return;
    }
    if keys.just_pressed(KeyCode::Escape) {
        state.cancel();
        return;
    }
    if reg.just_pressed(&keys, "viewpoint_save") || keys.just_pressed(KeyCode::NumpadEnter) {
        state.save();
        return;
    }
    edit_rows(&keys, reg, &time, &mut state, &mut held, shift);
}

/// The keys that act on the open editor: reset, scope, the row and the value (arrows and held
/// repeat). The arrows take Shift as a step size, so they match whatever modifier is held.
fn edit_rows(
    keys: &ButtonInput<KeyCode>,
    reg: &crate::action_keys::ActionKeys,
    time: &Time<Real>,
    state: &mut ViewpointState,
    held: &mut (Option<&'static str>, f32),
    shift: bool,
) {
    if reg.just_pressed_any_modifier(keys, "viewpoint_reset") {
        state.reset();
    }
    if reg.just_pressed(keys, "viewpoint_scope") && state.model_key.is_some() {
        state.scope_model = !state.scope_model;
    }
    if reg.just_pressed_any_modifier(keys, "brake_alt") {
        state.row = state.row.next();
    }
    if reg.just_pressed_any_modifier(keys, "throttle_alt") {
        state.row = state.row.prev();
    }
    let factor = if shift { COARSE_FACTOR } else { 1.0 };
    for (id, dir) in ADJUST_ACTIONS {
        if reg.just_pressed_any_modifier(keys, id) {
            *held = (Some(id), 0.0);
            let row = state.row;
            state.adjust(row, dir * factor);
        } else if reg.pressed_any_modifier(keys, id) && held.0 == Some(id) {
            held.1 += time.delta_secs();
            if held.1 >= REPEAT_DELAY {
                held.1 -= REPEAT_INTERVAL;
                let row = state.row;
                state.adjust(row, dir * factor);
            }
        }
    }
    if held.0.is_some_and(|id| !reg.pressed_any_modifier(keys, id)) {
        *held = (None, 0.0);
    }
}
