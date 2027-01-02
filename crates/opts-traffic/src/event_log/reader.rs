//! Independent read positions in a log.

use super::{EventLog, EventRecord};

/// One reader's place in the log of one world: the next record and the epoch it reads. Reading
/// moves only this place; the records stay for the other readers.
///
/// The position counts every record of the log and goes on across epochs. The epoch does not
/// follow silently: [`EventLog::read`] returns [`ReadError::EpochChanged`] before the first
/// record of a later one.
#[derive(Debug, PartialEq, Eq)]
pub struct EventReader {
    world_id: u64,
    /// The epoch of the records it reads.
    epoch: u32,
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
    /// The reader got every record of its epoch that was left, and the world has been reset or
    /// its graph replaced since. The reader now reads epoch `to`; the next read returns its
    /// records. No record is skipped.
    ///
    /// [`EventRecord::seq`] and [`EventRecord::sim_time`] start again in the new epoch: do not
    /// compare them with those of the old one. After a reset the agent ids start again too.
    EpochChanged {
        /// The epoch the reader has finished.
        from: u32,
        /// The epoch of its next unread record, or the log's current epoch when it has none.
        to: u32,
    },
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
            Self::EpochChanged { from, to } => {
                write!(f, "the traffic world went from epoch {from} to epoch {to}")
            }
            Self::OtherWorld { reader, log } => {
                write!(f, "a reader of world {reader} cannot read world {log}")
            }
        }
    }
}

impl std::error::Error for ReadError {}

impl EventLog {
    /// A new reader at the tail, in the current epoch: it gets the records published from now on
    /// and is not told of an earlier reset.
    #[must_use]
    pub fn reader(&self) -> EventReader {
        EventReader {
            world_id: self.world_id(),
            epoch: self.epoch,
            next: self.end(),
        }
    }

    /// The records of its epoch that `reader` has not read yet, oldest first, and moves it past
    /// them (also when the returned iterator is dropped early). One read never returns records of
    /// two epochs; a reader that wants every pending record reads until it gets none.
    ///
    /// # Errors
    ///
    /// [`ReadError::Gap`] when records were overwritten before this reader came; read again to go
    /// on. [`ReadError::EpochChanged`] when no record of the reader's epoch is left and the log is
    /// in a later one; read again to get that epoch's records. A gap is reported first.
    /// [`ReadError::OtherWorld`] when the reader was made for another world's log.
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
        // Epochs only grow along the log.
        let end = self.records.partition_point(|r| r.epoch <= reader.epoch);
        if skip == end && reader.epoch < self.epoch {
            let from = reader.epoch;
            // An epoch in between may have unread records: it comes first.
            let to = self.records.get(skip).map_or(self.epoch, |r| r.epoch);
            reader.epoch = to;
            return Err(ReadError::EpochChanged { from, to });
        }
        reader.next = self.first + end as u64;
        Ok(self.records.range(skip..end))
    }
}
