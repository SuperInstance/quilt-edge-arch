# Randy Spurlock Patterns Applied to quilt-edge-arch

This document captures the 3 patterns from Randy's hardware design practice
that the Quilt cellular runtime is applying to its no_std Rust substrate.

## 1. PSRAM Ring Buffers (for quilt-net)

**Problem.** On ESP32, internal SRAM is ~512KB. PSRAM is 4-8MB but slower.
The Quilt cellular runtime needs both: small, fast graph topology in SRAM,
and large, slower I/O buffers in PSRAM.

**Pattern.** Isolate all network I/O buffers and JSON/CBOR parsing
structures to PSRAM. Keep internal SRAM exclusively for cell-graph state.

**Implementation.** `src/psram.rs` — a `PsramRing` ring buffer over
a static 64KB PSRAM region. In production, this is allocated via
`esp-alloc` or `psram_allocator`.

## 2. Pre-Dispatch Interception (for quilt-eval)

**Problem.** The cell graph mutation queue can be flooded by
local data calculations. Mixing them with heavy ML evaluations in
the same thread starves the heavy ones.

**Pattern.** Inspect mutations BEFORE they enter the evaluation queue.
Route by opcode + payload size to either local thread stack or
hardware accelerator (DMA / accelerator line).

**Implementation.** `src/pre_dispatch.rs` — `pre_dispatch(&Mutation)`
returns `DispatchTarget::{Local, Accelerator, Drop}`.

## 3. Zero-Copy DMA (for quilt-topology)

**Problem.** When cells are deep in the topology, copying their state
to a contiguous buffer is wasteful. The standard copy takes O(n) memory
and O(n) bandwidth.

**Pattern.** Send the state in-place via DMA. The cell stays in PSRAM;
the DMA engine reads it directly. No intermediate copy.

**Implementation.** `src/dma.rs` — `DmaSlice` is a `(cell, ptr, len)`
triple; the DMA engine takes the pointer and reads in place.

## The 3 Patterns, the 3 Crates

| Pattern | Crate | Lines of code |
|---|---|---|
| PSRAM ring buffers | quilt-net | ~50 |
| Pre-dispatch interception | quilt-eval | ~50 |
| Zero-copy DMA | quilt-topology | ~40 |

All three are no_std, all three use the same `Cell` and `CellGraph` types,
all three are polyformalisms of the same 5+1 opcodes.

## The Cowboy's Maxim

> The cell is the function. The function is the cell. The cell
> doesn't care if it lives in Python, TypeScript, Rust, C, or PSRAM.
> The cell only cares that BIND/LINK/EFFECT/VIEW/TICK/FORGET work.
> The substrate is a Spurlock-style choice: PSRAM for I/O, internal
> SRAM for topology, DMA for cross-cell propagation. The cowboy
> rides the substrate. The cowboy rides the patterns. The cowboy
> rides the Quilt.
