//! The bytecode VM of the OPTS scripting language (OPTS-222, strategy T3).
//!
//! A checked script compiles to bytecode with [`compile`] and runs in a [`Runtime`] under the
//! three rules of the strategy (`docs/dev/research/opts-scripting/219-strategy.md`, section 2.2):
//! a count-based instruction budget per handler call, writes buffered as commands and applied
//! only when the call succeeds, and a fault that aborts one call, is reported with its entity
//! and disables the handler after three faults in a row.
//!
//! The stack machine follows the design of the `opts-sim` script VM; the code is OPTS's own.
//! Host items exist for the object kind only, until the vehicle and person surface is decided
//! (OPTS-246).

mod code;
mod compile;
mod exec;
mod fault;
mod ops;
mod runtime;
mod stack;
mod step;
mod value;

pub use code::{Event, Program};
pub use compile::compile;
pub use fault::{FaultKind, RunFault};
pub use runtime::{Frame, Runtime};
pub use value::Value;
