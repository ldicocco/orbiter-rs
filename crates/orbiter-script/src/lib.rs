//! Scripts in Lua for a world that needs no window.
//!
//! New: in the original this is a module, `LuaInterpreter.dll`, which calls the program.
//!
//! A script is a text that somebody writes while the simulator runs, or a file in the
//! folder `Script`. It asks ships for their state and gives them orders, with the same names
//! as in the original. While it waits, the world goes on.

mod air_pilot;
mod arithmetic;
mod asking;
mod cage;
mod draft;
mod functions;
pub mod helm;
mod interpreter;
pub mod names;
mod quadcopter;
mod questions;
pub mod requests;
pub mod scripts;
mod simulation;
mod tables;
mod values;
mod vessel;

pub use cage::Cage;
pub use interpreter::{Interpreter, Line, explain};
pub use scripts::{Script, ScriptPlugin};
pub use simulation::notes::Note;
