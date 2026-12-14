# Advent of Code 2026

One cargo package. Each day's code lives in its own day folder:

```
advent26/
├── Cargo.toml          # lib "common" + one [[bin]] per day
├── common/
│   └── common.rs       # shared functions for all days
├── day1/
│   ├── day1.rs         # day 1's code
│   ├── input.txt
│   └── input_example.txt
└── day2/
    ├── day2.rs
    ├── input.txt
    └── input_example.txt
```

## Run a day

```sh
cargo run --bin day1                        # uses day1/input_example.txt
cargo run --bin day1 -- day1/input.txt      # uses the real input
```

The default input path is absolute (relative to the repo), so it works from
any directory.

## Create a new day

```sh
./new_day.sh 3
```

This creates `day3/day3.rs`, empty `day3/input.txt` and
`day3/input_example.txt`, and adds a `[[bin]]` section to `Cargo.toml`.

## Shared functions

Add new helpers in `common/common.rs` and use them in a day via
`use common::read_numbers_from_file;` (the lib is named `common`).

## Test

```sh
cargo test          # tests for the common functions
cargo build         # builds all days
```
