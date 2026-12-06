# Advent of Code 2026

My solutions to [Advent of Code 2026](https://adventofcode.com/2026), written while learning Rust.

## Layout

- `src/bin/dayXX.rs`: one program per day, with tests that run against the puzzle's example.
- `src/lib.rs`: shared helpers (reading input).
- `inputs/`: puzzle inputs. Git ignores this folder, since inputs aren't meant to be shared.
- `scripts/new-day.ps1`: creates a new day from `scripts/template.rs` and fetches its input.

## One-time setup: your session cookie

Everyone gets a different puzzle input, so downloading it needs your login.

1. Log in at https://adventofcode.com, open dev tools (F12) > Application > Cookies, and copy the `session` value.
2. Save it so new terminals pick it up (keep it secret: it's your login):

   ```powershell
   setx AOC_SESSION "paste-the-cookie-here"
   ```

3. Open a new terminal.

## One-time setup: pre-commit hook

`.githooks/pre-commit` runs `cargo fmt --check` and `cargo clippy` before each commit, so problems
show up locally instead of failing on GitHub. Turn it on once per clone:

```powershell
git config core.hooksPath .githooks
```

To commit work in progress anyway, use `git commit --no-verify`.

If you'd rather skip this, paste the input from `https://adventofcode.com/2026/day/N/input` into `inputs/dayXX.txt` yourself.

## Each day

```powershell
./scripts/new-day.ps1 2          # creates src/bin/day02.rs and downloads inputs/day02.txt
```

1. Paste the example from the puzzle into `EXAMPLE` in the tests, put the expected answer in
   `part1_example`, and delete its `#[ignore]` line.
2. Write `part1` until the example passes:

   ```powershell
   cargo test --bin day02
   ```

3. Run it on your real input and submit the answer:

   ```powershell
   cargo run --release --bin day02
   ```

4. Part 2 unlocks: do the same with `part2` and `part2_example`.
5. Commit and push. The pre-commit hook checks formatting and lints; if it complains about
   formatting, run `cargo fmt` and commit again.

   ```powershell
   git add -A; git commit -m "Day 2"; git push
   ```

## Handy commands

| Command | What it does |
| --- | --- |
| `cargo test --bin day02 -- --nocapture` | Run tests and show `println!`/`dbg!` output |
| `cargo test --bin day02 part1` | Run only tests whose name contains `part1` |
| `cargo run --bin day02` | Run without optimisation: builds faster, runs slower, better for debugging |
| `cargo clippy --all-targets` | Lint: suggests more idiomatic Rust |
| `cargo doc --open` | Browse the standard library docs offline |
