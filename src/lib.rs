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
//!
//! # Example
//!
//! ```
//! use quilt_edge_arch::{CellGraph, CellId, CellState, Opcode};
//!
//! // Build a small cell graph.
//! let mut graph = CellGraph::new();
//! graph.add_cell(CellId(1)).unwrap();
//! graph.add_cell(CellId(2)).unwrap();
//! assert_eq!(graph.len(), 2);
//!
//! // Duplicate insert is rejected.
//! assert!(graph.add_cell(CellId(1)).is_err());
//!
//! // TICK advances alive cells.
//! graph.tick_all();
//! let c = graph.cell(CellId(1)).unwrap();
//! assert_eq!(c.tick, 1);
//! assert_eq!(c.state, CellState::Alive);
//!
//! // The 5+1 opcodes.
//! assert_eq!(Opcode::Bind.as_str(), "BIND");
//! assert_eq!(Opcode::Forget.as_str(), "FORGET");
//! ```

#![cfg_attr(feature = "no_std", no_std)]

#[cfg(feature = "no_std")]
extern crate alloc;

pub mod cell;
pub mod graph;
pub mod opcode;

#[cfg(feature = "psram")]
pub mod psram;

#[cfg(feature = "pre_dispatch")]
pub mod pre_dispatch;

#[cfg(feature = "dma")]
pub mod dma;

pub use cell::{Cell, CellId, CellState};
pub use graph::CellGraph;
pub use opcode::{OpCode, Opcode};
