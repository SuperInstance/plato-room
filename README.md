# plato-room — Knowledge as Spectral Graph

Knowledge rooms where tiles have dependencies, status, and confidence. The room computes its own conservation ratio — a spectral number about the shape of its dependency graph. Pure Rust, zero dependencies.

**Part of the [Plato](https://github.com/SuperInstance/plato-shell) ecosystem.**

## What This Gives You

- **Tiles with dependencies** — markdown + YAML front-matter, typed (Fact, Proof, Failure, Benchmark, Code, etc.)
- **Conservation ratio** — the largest eigenvalue of the confidence-weighted dependency matrix, divided by the sum of all of them. The matrix can have negative eigenvalues, so the ratio can be over 1
- **Dependency DAG** — tiles reference each other; the room resolves the graph
- **Failure tiles** — first-class failures with reasons, not just missing success
- **Next-tile suggestions** — failures first, then frontier tiles, then gaps

## Quick Start

```rust
use plato_room::room::Room;
use plato_room::tile::Tile;

let mut room = Room {
    name: "graph-theory".into(),
    tiles: vec![],
};

// Add tiles (or load from markdown files)
room.insert(Tile::from_markdown(r#"
---
id: fourier-basics
kind: Fact
status: Verified
confidence: 0.95
dependencies: complex-numbers, euler-formula
---
Fourier transform decomposes signals into frequency components.
"#)?);

// Conservation ratio
let cr = room.conservation();
println!("Room CR: {:.4}", cr);

// What should I work on next?
let next = room.suggest_next();
```

### Tile Format

```markdown
---
id: fourier-basics
room: signal-processing
kind: Fact
status: Verified
title: Fourier transform decomposes signals into frequency components
confidence: 0.95
dependencies: complex-numbers, euler-formula
tags: math, transforms, frequency
---
The Fourier transform converts a time-domain signal into its frequency-domain representation.
```

**Tile kinds:** Fact, Proof, Failure, Benchmark, Code, Observation, Conjecture, Retracted
**Tile status:** Verified, Partial, Failed, Conjecture, Retracted

`room_alignment` compares the shape of two graphs, not their content. Two unrelated rooms of the same shape score 1.

A confidence outside 0 to 1, a field given twice, or two tiles with one id is an error.

## How It Fits

The knowledge substrate. [plato-loader](https://github.com/SuperInstance/plato-loader) reads tiles from rooms. [plato-memory](https://github.com/SuperInstance/plato-memory) stores loaded knowledge for agents. The conservation ratio guides what to verify next.

## Install

```bash
cargo add plato-room
```

The newest version number: see crates.io.

## Version history

See [CHANGELOG.md](CHANGELOG.md).

## Testing

```bash
cargo test
```

## License

MIT
