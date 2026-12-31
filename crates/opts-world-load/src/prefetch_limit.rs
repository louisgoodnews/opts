//! How many tile files are parsed ahead of their build (M-0024, ISS-070, ISS-160).
//!
//! One value sets both the in-flight limit of the parse coordinator and the window of queued
//! tiles that are requested (see `tile::streaming::prefetch_tiles`). The value follows the logical
//! core count: the frame thread, rendering and audio need cores too, so half of them parse, and
//! each parsed tile stays in memory until its build takes it.

use std::num::NonZeroUsize;

/// The fewest parses ahead of the build, also used when the core count is unknown.
const MIN_PREFETCH: usize = 2;
/// The most parses ahead of the build: each parsed tile is held in memory until it is built.
const MAX_PREFETCH: usize = 8;

/// The number of tile parses that run ahead of the build, for `logical_cores` cores.
///
/// Half the cores, clamped to `2..=8`. `None` (the core count could not be read) gives the
/// minimum of 2.
#[must_use]
pub fn prefetch_limit(logical_cores: Option<usize>) -> usize {
    logical_cores.map_or(MIN_PREFETCH, |cores| {
        (cores / 2).clamp(MIN_PREFETCH, MAX_PREFETCH)
    })
}

/// [`prefetch_limit`] for the cores of this machine, read once when a load job is made.
///
/// Uses `std::thread::available_parallelism` (the same count `opts-hardware` reports as
/// `logical_cores`) instead of depending on `opts-hardware`, which probes the whole system.
#[must_use]
pub fn for_this_host() -> usize {
    prefetch_limit(
        std::thread::available_parallelism()
            .ok()
            .map(NonZeroUsize::get),
    )
}

#[cfg(test)]
mod tests {
    use super::prefetch_limit;

    #[test]
    fn the_limit_is_half_the_cores_clamped_to_two_and_eight() {
        assert_eq!(prefetch_limit(Some(1)), 2);
        assert_eq!(prefetch_limit(Some(2)), 2);
        assert_eq!(prefetch_limit(Some(4)), 2);
        assert_eq!(prefetch_limit(Some(8)), 4);
        assert_eq!(prefetch_limit(Some(16)), 8);
        assert_eq!(prefetch_limit(Some(64)), 8);
    }

    #[test]
    fn an_unknown_core_count_gives_two() {
        assert_eq!(prefetch_limit(None), 2);
    }
}
