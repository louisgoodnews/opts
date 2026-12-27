//! Faults: why a handler call stopped, and the report the runtime keeps for it.

use super::code::{Event, Program};

/// Faults in a row after which a handler is disabled.
pub const DISABLE_AFTER: u32 = 3;

/// Why a handler call was aborted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FaultKind {
    /// A division or remainder with a zero divisor.
    DivideByZero,
    /// An integer result outside the `int` range.
    Overflow,
    /// An `int` and a `float` meet in one operation, or an `int` is stored as a `float`.
    MixedNumbers,
    /// The call used its whole instruction budget; the number is the budget.
    Budget(u64),
    /// The VM met a state the checker should have ruled out. Names what failed.
    Internal(&'static str),
}

/// A fault raised inside one instruction, before it is tied to an entity.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Fault {
    /// What went wrong.
    pub kind: FaultKind,
    /// Line of the instruction.
    pub line: u32,
    /// Column of the instruction.
    pub column: u32,
    /// Instructions run in the call before the fault.
    pub executed: u64,
}

/// One fault as the runtime reports it: the script, the entity and the source position.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunFault {
    /// The entity the script is attached to.
    pub entity: u64,
    /// The handler that faulted; `None` for the state initialisers.
    pub event: Option<Event>,
    /// The file of the script.
    pub file: String,
    /// Line of the instruction.
    pub line: u32,
    /// Column of the instruction.
    pub column: u32,
    /// What went wrong.
    pub kind: FaultKind,
    /// Whether this fault disabled the handler.
    pub disabled: bool,
}

impl RunFault {
    /// The message for the output panel and the problems list.
    #[must_use]
    pub fn message(&self) -> String {
        let cause = match &self.kind {
            FaultKind::DivideByZero => "division by zero".to_string(),
            FaultKind::Overflow => "integer overflow".to_string(),
            FaultKind::MixedNumbers => {
                "int and float do not mix; write 2.0 for a float (decision 0076)".to_string()
            }
            FaultKind::Budget(count) => format!("instruction budget of {count} exceeded"),
            FaultKind::Internal(what) => format!("internal VM error ({what})"),
        };
        if self.disabled {
            format!("{cause}; the handler is disabled after {DISABLE_AFTER} faults in a row")
        } else {
            cause
        }
    }
}

/// Ties a fault to its script, entity and handler.
pub(super) fn report(
    program: &Program,
    entity: u64,
    event: Option<Event>,
    fault: Fault,
    disabled: bool,
) -> RunFault {
    RunFault {
        entity,
        event,
        file: program.file.clone(),
        line: fault.line,
        column: fault.column,
        kind: fault.kind,
        disabled,
    }
}
