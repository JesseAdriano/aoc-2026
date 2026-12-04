# Advent of Code 2026

A small, dependency-free Rust scaffold for working through Advent of Code.
Inspired by [advent-of-code-rust](https://github.com/fspoettel/advent-of-code-rust).

## Commands

Create a day's solution and its empty input/example files:

```sh
cargo scaffold 1
```

Paste the puzzle input into `inputs/01.txt` and the example into
`examples/01.txt`, then implement `part_one` and `part_two` in
`src/bin/01.rs`.

Run a solution:

```sh
cargo solve 1
cargo solve 1 --release
```

Run its tests:

```sh
cargo test --bin 01
```

The scaffold refuses to overwrite an existing day. Personal puzzle inputs in
`inputs/` are ignored by Git; examples and solutions are tracked.
