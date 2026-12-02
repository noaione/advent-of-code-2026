# Advent of Code 2026

Been a while since I did any of these.

## Start a new day

```
cargo run -- new 5
```

generates:
- `src/days/day05.rs`: stub for solution.
- `inputs/day05.txt`: the input for the puzzle

Put the puzzle's examples in the `examples!` block at the bottom of the day file.

New days are registered automatically (see `build.rs`), so there's nothing else to edit.

## Run

```
cargo run --release -- 5          # both parts, real input
cargo run --release -- 5 2        # part 2 only
cargo test day05                  # run that day's examples
```
