use arch_program::entrypoint;

use processor::process_instruction;

pub mod instructions;
pub mod processor;
pub mod state;
pub mod error;

entrypoint!(process_instruction);
