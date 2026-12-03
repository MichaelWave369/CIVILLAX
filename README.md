# CIVILLAX — Parallax Civilization Engine

Build the future. Record the truth.

Civillax is an open civilization simulation project recovered from the July 22, 2026 Master Game Design Specification v0.1. Its goal is a world that can continue without its Custodian.

## Operation First Flame / milestone 01

A dependency-free Rust systems prototype of **First Village: The Water Question**. Thirty-four persistent citizen IDs share a damaged water system. Three fixed policies compete under identical seeded conditions. The daily ledger records supply, allocation, unmet need, and infrastructure changes.

```sh
cargo test --locked
cargo run --locked --release -- 369 36 repair
cargo run --locked --release -- 369 36 ration
cargo run --locked --release -- 369 36 upstream
```

Arguments: seed (u64), days (0–366), policy (ration, repair, upstream). Output is CSV; water is measured in abstract units, not liters. Each citizen needs two units per day. Policy selection is explicit; no real-world decisions or model calls occur.

The prototype is not the full First Village campaign, not a hydrological or medical model, and not yet a 3D world. No autonomous governance, health, reproduction, persistent save format, or Ori runtime is implemented.

See [design continuity](docs/design-continuity.md) and [roadmap](docs/roadmap.md).
