//! Shared helpers for every day's solution.

use std::path::PathBuf;

/// Reads `inputs/dayXX.txt` from the repo root.
///
/// Windows line endings are normalised to `\n`, so a pasted input behaves
/// the same as a downloaded one.
pub fn read_input(day: u8) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("inputs")
        .join(format!("day{day:02}.txt"));
    match std::fs::read_to_string(&path) {
        Ok(text) => text.replace("\r\n", "\n"),
        Err(err) => panic!(
            "couldn't read {}: {err}\n\
             Run `./scripts/new-day.ps1 {day}` with AOC_SESSION set, \
             or paste your puzzle input into that file.",
            path.display()
        ),
    }
}
