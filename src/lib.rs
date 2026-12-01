//! Shared helpers for all years and days.

use std::fmt::Display;
use std::time::Instant;

/// Reads `inputs/YYYY/NN.txt`.
pub fn read_input(year: u16, day: u8) -> String {
    let path = format!("{}/inputs/{year}/{day:02}.txt", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(&path).unwrap_or_else(|_| {
        panic!("Missing {path}. Fetch it with `./aoc input {year} {day}` (needs your session token).")
    })
}

/// Runs a solver, printing its answer and how long it took.
pub fn run<T: Display>(part: u8, solve: impl FnOnce() -> T) {
    let start = Instant::now();
    let answer = solve();
    println!("Part {part}: {answer}  ({:.2?})", start.elapsed());
}
