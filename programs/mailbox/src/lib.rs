#[cfg(not(feature = "no-entrypoint"))]
use arch_program::entrypoint;
#[cfg(not(feature = "no-entrypoint"))]
use processor::process_instruction;

pub mod instructions;
pub mod processor;
pub mod state;
pub mod error;

#[cfg(not(feature = "no-entrypoint"))]
entrypoint!(process_instruction);
