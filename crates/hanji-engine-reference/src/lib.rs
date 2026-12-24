#![forbid(unsafe_code)]

pub mod conditions;
pub mod corpus;
pub mod draws;
pub mod engine_side;
pub mod failure;
pub mod generator;
pub mod known;
pub mod pieces;
pub mod recorder;
pub mod recordings;
pub mod report;
pub mod shown;
pub mod steps;

#[cfg(all(target_os = "macos", feature = "reference"))]
mod allowed;
#[cfg(all(target_os = "macos", feature = "reference"))]
pub mod comparison;
#[cfg(all(target_os = "macos", feature = "reference"))]
mod history_watch;
#[cfg(all(target_os = "macos", feature = "reference"))]
pub mod measuring;
#[cfg(all(target_os = "macos", feature = "reference"))]
pub mod memory;
#[cfg(all(target_os = "macos", feature = "reference"))]
mod moment;
#[cfg(all(target_os = "macos", feature = "reference"))]
pub mod reference_side;
#[cfg(all(target_os = "macos", feature = "reference"))]
mod rewriting;
#[cfg(all(target_os = "macos", feature = "reference"))]
mod sizes;
#[cfg(all(target_os = "macos", feature = "reference"))]
pub mod speed;
#[cfg(all(target_os = "macos", feature = "reference"))]
mod stand_ins;
#[cfg(all(target_os = "macos", feature = "reference"))]
mod taking_back;
#[cfg(all(target_os = "macos", feature = "reference"))]
pub mod written_state;
