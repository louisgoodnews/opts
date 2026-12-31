//! The runtime of one script instance on one entity: its state, its committed outputs, its
//! faults and the health of each handler.
//!
//! A handler call works on a copy of the state. Its writes are buffered; when it finishes they
//! are applied, and when it faults nothing changes except the fault report. A handler that
//! faults [`DISABLE_AFTER`] times in a row is disabled until the script is reloaded.

use std::collections::BTreeMap;

use super::code::{Event, Program, LIT};
use super::exec::{execute, Command, Host};
use super::fault::{report, Fault, RunFault, DISABLE_AFTER};
use super::value::Value;

/// The step values a tick handler reads.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Frame {
    /// The fixed step index.
    pub step: i64,
    /// The step length in seconds.
    pub dt: f64,
}

/// How a handler has behaved so far.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
struct Health {
    faults_in_row: u32,
    disabled: bool,
}

/// One script running on one entity.
#[derive(Debug, Clone, PartialEq)]
pub struct Runtime {
    program: Program,
    entity: u64,
    budget: u64,
    state: Vec<Value>,
    outputs: BTreeMap<String, Value>,
    health: Vec<Health>,
    printed: Vec<String>,
    faults: Vec<RunFault>,
    last_instructions: u64,
}

impl Runtime {
    /// Creates the instance for `entity` and runs the state initialisers under `budget`.
    ///
    /// # Errors
    ///
    /// Returns the fault of an initialiser; the instance is not created then.
    pub fn new(program: Program, entity: u64, budget: u64) -> Result<Self, RunFault> {
        let outputs = program.outputs.iter().cloned().collect();
        let mut runtime = Self {
            state: vec![Value::Nothing; program.state_count],
            outputs,
            health: vec![Health::default(); program.hooks.len()],
            printed: Vec::new(),
            faults: Vec::new(),
            last_instructions: 0,
            program,
            entity,
            budget,
        };
        let host = Host {
            step: 0,
            dt: 0.0,
            name: &runtime.program.name,
            outputs: &runtime.outputs,
        };
        let init = execute(&runtime.program.init, &mut runtime.state, host, budget);
        match init {
            Ok(outcome) => {
                runtime.last_instructions = outcome.executed;
                Ok(runtime)
            }
            Err(fault) => Err(report(&runtime.program, entity, None, fault, false)),
        }
    }

    /// Runs the `on spawn` block. Returns `false` if there is none, or it is disabled.
    pub fn spawn(&mut self) -> bool {
        self.run_hook(Event::Spawn, Frame { step: 0, dt: 0.0 })
    }

    /// Runs the `on tick` block for one step. Returns `false` if there is none, or it is disabled.
    pub fn tick(&mut self, frame: Frame) -> bool {
        self.run_hook(Event::Tick, frame)
    }

    /// The committed value of an output, if the script declares it.
    #[must_use]
    pub fn output(&self, name: &str) -> Option<&Value> {
        self.outputs.get(name)
    }

    /// The state variables, in declaration order.
    #[must_use]
    pub fn state(&self) -> &[Value] {
        &self.state
    }

    /// Whether the handler for `event` was disabled by repeated faults.
    #[must_use]
    pub fn disabled(&self, event: Event) -> bool {
        self.program
            .hooks
            .iter()
            .position(|hook| hook.event == event)
            .is_some_and(|index| self.health[index].disabled)
    }

    /// The instructions the last handler call ran, whether it finished or faulted.
    #[must_use]
    pub fn last_instructions(&self) -> u64 {
        self.last_instructions
    }

    /// Takes the printed lines committed since the last call.
    pub fn take_printed(&mut self) -> Vec<String> {
        std::mem::take(&mut self.printed)
    }

    /// Takes the fault reports since the last call.
    pub fn take_faults(&mut self) -> Vec<RunFault> {
        std::mem::take(&mut self.faults)
    }

    fn host(&self, frame: Frame) -> Host<'_> {
        Host {
            step: frame.step,
            dt: frame.dt,
            name: &self.program.name,
            outputs: &self.outputs,
        }
    }

    /// Runs the block for `event` on a copy of the state and commits it, or reports its fault.
    fn run_hook(&mut self, event: Event, frame: Frame) -> bool {
        let Some(index) = self
            .program
            .hooks
            .iter()
            .position(|hook| hook.event == event)
        else {
            return false;
        };
        if self.health[index].disabled {
            return false;
        }
        let mut state = self.state.clone();
        let chunk = &self.program.hooks[index].chunk;
        match execute(chunk, &mut state, self.host(frame), self.budget) {
            Ok(outcome) => {
                self.last_instructions = outcome.executed;
                self.state = state;
                self.commit(outcome.commands);
                self.health[index].faults_in_row = 0;
                true
            }
            Err(fault) => {
                self.record_fault(index, fault);
                false
            }
        }
    }

    /// Applies the buffered writes of a call that finished, in order.
    fn commit(&mut self, commands: Vec<Command>) {
        for command in commands {
            match command {
                Command::SetLit(value) => {
                    self.outputs.insert(LIT.to_string(), value);
                }
                Command::Print(text) => self.printed.push(text),
            }
        }
    }

    /// Counts a fault against the handler and keeps its report.
    fn record_fault(&mut self, index: usize, fault: Fault) {
        self.last_instructions = fault.executed;
        let health = &mut self.health[index];
        health.faults_in_row += 1;
        health.disabled = health.faults_in_row >= DISABLE_AFTER;
        let disabled = health.disabled;
        let event = self.program.hooks[index].event;
        let report = report(&self.program, self.entity, Some(event), fault, disabled);
        self.faults.push(report);
    }
}
