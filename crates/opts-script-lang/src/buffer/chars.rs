//! Character boundary and line-end helpers of the editing buffer.
//!
//! Every position is a byte offset, so these helpers never split a UTF-8 sequence.

/// Turns `\r\n` line ends into `\n`.
pub(super) fn normalise(text: &str) -> String {
    text.replace("\r\n", "\n")
}

/// Largest character boundary at or below `offset`, within the text.
pub(super) fn clamp_boundary(text: &str, offset: usize) -> usize {
    let mut offset = offset.min(text.len());
    while !text.is_char_boundary(offset) {
        offset -= 1;
    }
    offset
}

/// Start of the character before `offset` (0 at the start).
pub(super) fn prev_boundary(text: &str, offset: usize) -> usize {
    text[..offset]
        .char_indices()
        .next_back()
        .map_or(0, |(index, _)| index)
}

/// End of the character after `offset` (the text end at the end).
pub(super) fn next_boundary(text: &str, offset: usize) -> usize {
    text[offset..]
        .chars()
        .next()
        .map_or(text.len(), |ch| offset + ch.len_utf8())
}
