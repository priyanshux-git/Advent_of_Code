# Advent of Code

Solutions for [Advent of Code](https://adventofcode.com) events written in Rust.

## How to run

Puzzle inputs are downloaded automatically from [adventofcode.com](https://adventofcode.com) and cached in `inputs/<year>/day<day>.txt`.
Create a file named `cookie.txt` in the root directory of this repository and paste your `adventofcode.com` session cookie inside it.

```bash
cargo run --release              # Run all solutions
cargo run --release -- all       # Run all solutions
cargo run --release -- latest    # Run only the latest solution
cargo run --release -- 2025      # Run all solutions for 2025
cargo run --release -- 2025 6    # Run a specific day (e.g. 2025 day 6)
cargo run -- --help              # Show CLI usage
```

## Adding a new solution

Solutions are auto-discovered by `build.rs` from `src/aoc<year>/day<day>.rs` (for example, `src/aoc2025/day7.rs`).
Just create the file with:

```rust
pub fn solve(input: &str) {
    // ...
}
```
