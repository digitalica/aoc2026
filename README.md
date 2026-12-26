# Advent of Code 2026

Solutions in Rust: one Cargo workspace, one crate per day.

Save your puzzle input as `day01/input.txt` (ignored by git), then:

```sh
cargo test -p day01            # check against the puzzle examples
cargo run -p day01             # solve with your own input
cargo run --release -p day01   # same, optimized
```

To start a new day:

```sh
mkdir -p day02/src
sed 's/day01/day02/' day01/Cargo.toml > day02/Cargo.toml
cp day01/src/main.rs day02/src/main.rs   # then clear out the old solution
```
