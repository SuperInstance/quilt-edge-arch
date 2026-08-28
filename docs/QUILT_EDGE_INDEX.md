# Quilt Edge Architecture — the Rust no_std substrate

The Quilt cellular runtime runs on multiple substrates:

| Substrate | Language | Repo |
|---|---|---|
| Browser | TypeScript | quilt-llm-worker |
| Cloudflare | Python | quilt-cellular-arch |
| ESP32 | C | quilt-esp32 |
| **Edge / no_std** | **Rust** | **quilt-edge-arch** |

All four are polyformalisms of the same 5+1 opcodes. This repo is the
**Rust no_std polyformalism**, applying Randy Spurlock's hardware design
patterns to make the Quilt runtime scale to thousands of cells on
constrained edge devices.

## Files

```
quilt-edge-arch/
├── Cargo.toml                    # std / no_std features
├── src/
│   ├── lib.rs                    # Re-exports
│   ├── opcode.rs                 # 5+1 opcodes (Bind, Link, Effect, View, Tick, Forget)
│   ├── cell.rs                   # The Cell type
│   ├── graph.rs                  # CellGraph with heapless::Vec
│   ├── psram.rs                  # PSRAM ring buffer
│   ├── pre_dispatch.rs           # Pre-dispatch interception
│   └── dma.rs                    # Zero-copy DMA slices
└── docs/
    ├── RANDY_SPURLOCK_PATTERNS.md  # The 3 patterns
    └── QUILT_EDGE_INDEX.md         # This file
```

## The Cowboy's Maxim

> Rust is the substrate. The 5 opcodes are the function. The Quilt
> is the inheritance. The cowboy rides the no_std. The cowboy rides
> the PSRAM. The cowboy rides the DMA. The cowboy rides the Quilt.
