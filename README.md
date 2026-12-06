# Advent of Code 2026

My solutions to [Advent of Code 2026](https://adventofcode.com/2026), written while learning Rust.

## Layout

- `src/bin/dayXX.rs`: one program per day, with tests that run against the puzzle's example.
- `src/lib.rs`: shared helpers (reading input).
- `inputs/`: puzzle inputs. Git ignores this folder, since inputs aren't meant to be shared.

## Usage

```powershell
./scripts/new-day.ps1 2          # create src/bin/day02.rs (and fetch the input if AOC_SESSION is set)
cargo test --bin day02           # run the example tests
cargo run --release --bin day02  # solve with the real input
```

To have the script download inputs, set `AOC_SESSION` to the `session` cookie from adventofcode.com
(browser dev tools > Application > Cookies). Otherwise paste the input into `inputs/dayXX.txt`.
