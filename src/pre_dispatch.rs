//! Pre-dispatch interception (Randy's NVIDIA patent US9331869B2 applied to quilt-eval)
//!
//! Incoming cell mutations are inspected BEFORE they enter the evaluation
//! queue. Local data calculations run in the normal thread stack. Heavy
//! vector / ML operations are ripped out of the standard loop and routed
//! to hardware acceleration (DMA / accelerator line).

use crate::cell::{Cell, CellId};
use crate::opcode::Opcode;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DispatchTarget {
    /// Local thread stack — no overhead
    Local,
    /// Hardware acceleration line (DMA, accelerator)
    Accelerator,
    /// Drop the packet (e.g. duplicate or already-applied)
    Drop,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Mutation {
    pub cell: CellId,
    pub opcode: Opcode,
    /// Size in bytes of the payload (rough)
    pub payload_bytes: u16,
}

pub fn pre_dispatch(m: &Mutation) -> DispatchTarget {
    // Local data calculation: small payload, simple opcode
    if m.payload_bytes < 64 {
        return DispatchTarget::Local;
    }
    // Heavy vector: BIND or EFFECT with large payload
    if matches!(m.opcode, Opcode::Bind | Opcode::Effect) && m.payload_bytes >= 1024 {
        return DispatchTarget::Accelerator;
    }
    // Default: local
    DispatchTarget::Local
}
