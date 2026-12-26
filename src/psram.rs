//! PSRAM ring buffers (Randy Spurlock's approach for quilt-net)
//!
//! PSRAM is external SPI SRAM on ESP32 — bigger than internal SRAM but
//! slower. The trick: route I/O buffers and parsed structures to PSRAM,
//! keep internal SRAM for graph topology.
//!
//! This is a no_std ring buffer over a static PSRAM region.

use core::cell::UnsafeCell;
use core::sync::atomic::{AtomicUsize, Ordering};

pub const PSRAM_RING_SIZE: usize = 64 * 1024; // 64KB

#[repr(C, align(4))]
pub struct PsramRing {
    /// The buffer. UnsafeCell because we want shared access.
    buf: UnsafeCell<[u8; PSRAM_RING_SIZE]>,
    head: AtomicUsize,
    tail: AtomicUsize,
}

unsafe impl Sync for PsramRing {}

impl PsramRing {
    pub const fn new() -> Self {
        Self {
            buf: UnsafeCell::new([0u8; PSRAM_RING_SIZE]),
            head: AtomicUsize::new(0),
            tail: AtomicUsize::new(0),
        }
    }

    pub fn push(&self, byte: u8) -> Result<(), &'static str> {
        let head = self.head.load(Ordering::Relaxed);
        let next = (head + 1) % PSRAM_RING_SIZE;
        if next == self.tail.load(Ordering::Acquire) {
            return Err("ring full");
        }
        unsafe {
            (*self.buf.get())[head] = byte;
        }
        self.head.store(next, Ordering::Release);
        Ok(())
    }

    pub fn pop(&self) -> Option<u8> {
        let tail = self.tail.load(Ordering::Relaxed);
        if tail == self.head.load(Ordering::Acquire) {
            return None;
        }
        let byte = unsafe { (*self.buf.get())[tail] };
        self.tail
            .store((tail + 1) % PSRAM_RING_SIZE, Ordering::Release);
        Some(byte)
    }

    pub fn len(&self) -> usize {
        let head = self.head.load(Ordering::Relaxed);
        let tail = self.tail.load(Ordering::Relaxed);
        if head >= tail {
            head - tail
        } else {
            PSRAM_RING_SIZE - tail + head
        }
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}
