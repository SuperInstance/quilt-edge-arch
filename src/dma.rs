//! Zero-copy DMA registries (Randy's third pattern, for quilt-topology)
//!
//! When cells are deep in the topology, copying their state to a
//! contiguous buffer is wasteful. DMA lets us send the state in-place.
//!
//! In no_std on ESP32, this is typically esp-dma or a HAL-level memcpy.

use crate::cell::CellId;

pub const DMA_ALIGN: usize = 4;

#[derive(Debug, Clone, Copy)]
pub struct DmaSlice {
    pub cell: CellId,
    pub ptr: *const u8,
    pub len: usize,
}

// Safety: ptr must point to a static, aligned buffer
unsafe impl Send for DmaSlice {}
unsafe impl Sync for DmaSlice {}

impl DmaSlice {
    /// Create a DMA slice. Caller must ensure ptr is aligned to DMA_ALIGN
    /// and points to a static, Send-safe buffer.
    pub const fn new(cell: CellId, ptr: *const u8, len: usize) -> Self {
        Self { cell, ptr, len }
    }
}
