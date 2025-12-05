//! Simple CLI for the Sudoku solver - OPTIONAL
//!
//! This is a basic CLI runner for testing your solver.
//! It is NOT required for the assignment - all grading is done via `cargo test` and `cargo bench`

use std::env;
use std::fs::File;
use std::io::BufReader;
use sudoku_solver::{ProcessConfig, ProcessMode, SudokuEngine};

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        eprintln!("Usage: {} <puzzle_file>", args[0]);
        eprintln!("\nNote: This CLI solves all puzzles in the file.");
        eprintln!("For grading, use: cargo test");
        std::process::exit(1);
    }

    let filename = &args[1];

    let file = File::open(filename).expect("Failed to open puzzle file");
    let reader = BufReader::new(file);

    let mut engine = SudokuEngine::new();
    let config = ProcessConfig {
        mode: ProcessMode::SolveAll,
    };

    println!("Processing puzzles from: {}", filename);
    let result = engine.process(reader, config);

    println!("\nResults:");
    println!("  Attempted: {}", result.stats.puzzles_attempted);
    println!("  Solved: {}", result.stats.puzzles_solved);

    if result.stats.puzzles_attempted > 0 {
        let success_rate =
            (result.stats.puzzles_solved as f64 / result.stats.puzzles_attempted as f64) * 100.0;
        println!("  Success rate: {:.1}%", success_rate);
    }
}
