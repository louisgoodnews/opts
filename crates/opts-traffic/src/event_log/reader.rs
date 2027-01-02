//! Independent read positions in a log.

use super::{EventLog, EventRecord};

/// One reader's place in the log of one world. Reading moves only this place; the records stay
/// for the other readers.
#[derive(Debug, PartialEq, Eq)]
pub struct EventReader {
    world_id: u64,
    /// Position of the next record to read.
    next: u64,
}

/// Records a reader did not read before the ring overwrote them. Positions count every record
/// ever appended to the log.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Gap {
    /// Position of the first record the reader lost.
    pub first_missing: u64,
    /// Position of the oldest record still there: the reader goes on with it.
    pub next_available: u64,
}

/// Why a read returned no records.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReadError {
    /// The reader fell behind the ring. It now stands at [`Gap::next_available`]; the next read
    /// returns the records from there.
    Gap(Gap),
    /// The reader belongs to the log of another world (a clone has a log of its own).
    OtherWorld {
        /// The world the reader was made for.
        reader: u64,
        /// The world of this log.
        log: u64,
    },
}

impl std::fmt::Display for ReadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Gap(g) => write!(
                f,
                "the event log overwrote records {} to {} before they were read",
                g.first_missing,
                g.next_available - 1
            ),
            Self::OtherWorld { reader, log } => {
                write!(f, "a reader of world {reader} cannot read world {log}")
            }
        }
    }
}

impl std::error::Error for ReadError {}

impl EventLog {
    /// A new reader at the tail: it gets the records published from now on.
    #[must_use]
    pub fn reader(&self) -> EventReader {
        EventReader {
            world_id: self.world_id(),
            next: self.end(),
        }
    }

    /// The records `reader` has not read yet, oldest first, and moves it past them (also when the
    /// returned iterator is dropped early).
    ///
    /// # Errors
    ///
    /// [`ReadError::Gap`] when records were overwritten before this reader came; read again to go
    /// on. [`ReadError::OtherWorld`] when the reader was made for another world's log.
    pub fn read(
        &self,
        reader: &mut EventReader,
    ) -> Result<impl ExactSizeIterator<Item = &EventRecord>, ReadError> {
        if reader.world_id != self.world_id() {
            return Err(ReadError::OtherWorld {
                reader: reader.world_id,
                log: self.world_id(),
            });
        }
        if reader.next < self.first {
            let gap = Gap {
                first_missing: reader.next,
                next_available: self.first,
            };
            reader.next = self.first;
            return Err(ReadError::Gap(gap));
        }
        // At most the ring's length, so it fits.
        let skip = (reader.next - self.first) as usize;
        reader.next = self.end();
        Ok(self.records.range(skip..))
    }
}
