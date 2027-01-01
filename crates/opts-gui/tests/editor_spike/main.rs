//! OPTS-225 spike: can Bevy 0.20 `EditableText` drive a 500-line code buffer? Headless evidence for
//! `docs/dev/research/opts-scripting/225-editor-spike.md`. Keys are real `KeyboardInput` messages
//! handled by Bevy's `TextInputPlugin`; layout is the real UI layout without a renderer.

mod buffer;
mod caret;
mod editing;
mod highlight;
mod pointer;
mod scrolling;
mod support;
mod undo;
mod wheel;
