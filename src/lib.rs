//! quilt-edge-arch
//!
//! The Quilt cellular runtime on the edge: PSRAM ring buffers,
//! pre-dispatch interception, zero-copy DMA.
//!
//! This is the home of the "edge" polyformalism: same 5+1 opcodes,
//! different substrate. Where `quilt-esp32` is C, `quilt-edge-arch`
//! is Rust no_std. Where `quilt-llm-worker` is CF, this is silicon.
//!
//! The 5 opcodes are the same: BIND, LINK, EFFECT, VIEW, TICK, FORGET.
//! What changes is the substrate that runs them.

#![cfg_attr(feature = "no_std", no_std)]

#[cfg(feature = "no_std")]
extern crate alloc;

pub mod opcode;
pub mod cell;
pub mod graph;

#[cfg(feature = "psram")]
pub mod psram;

#[cfg(feature = "pre_dispatch")]
pub mod pre_dispatch;

#[cfg(feature = "dma")]
pub mod dma;

pub use opcode::{Opcode, OpCode};
pub use cell::{Cell, CellId, CellState};
pub use graph::CellGraph;
