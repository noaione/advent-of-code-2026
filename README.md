# Advent of Code 2026

Been a while since I did any of these.

## Start a new day

```
cargo run -- new 5
```

generates:
- `src/days/day05.rs`: stub for solution.
- `inputs/day05.txt`: the input for the puzzle
- `inputs/day05.example.txt`: the example input, copied from the puzzle description.
- `inputs/day05.expected.txt`: the expected output for the example input, copied from the puzzle description.

New days are registered automatically (see `build.rs`), so there's nothing else to edit.

## Run

```
cargo run --release -- 5          # both parts, real input
cargo run --release -- 5 2        # part 2 only
cargo run --release -- 5 -e       # example input, checked against expected.txt
```

With `-e`, each part prints `OK`, or `MISMATCH (expected X)`, or only the answer if the expected line is blank.
