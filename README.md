# 🎄 Advent of Code

Advent of Code puzzles in Rust. See [adventofcode.com](https://adventofcode.com/).

## Setup

Requires [Rust](https://rustup.rs/). Dev tools:

```bash
rustup component add clippy rustfmt
cargo install --locked just cargo-nextest cargo-deny
```

Puzzle inputs are not committed. Save yours as `inputs/dayNN.txt`
(e.g. `inputs/day01.txt`).

## Usage

Run a day from the project root:

```bash
cargo run --release --bin day01
```

Run the tests:

```bash
cargo nextest run
```

Run all checks (format, clippy, tests, cargo-deny):

```bash
just check
```

## Layout

- `src/bin/dayNN.rs`: solution for each day
- `src/lib.rs`: shared helpers
- `inputs/`: puzzle inputs (gitignored)
