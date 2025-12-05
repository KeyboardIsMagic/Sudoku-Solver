//! Core API for the Sudoku solver

use std::collections::HashMap;
use std::fmt;
use std::io::BufRead;

/// A Sudoku puzzle (9x9)
#[derive(Clone, Debug, PartialEq)]
pub struct Puzzle {
    grid: [[u8; 9]; 9],
}

impl Puzzle {
    /// Create a new puzzle from a 9x9 grid
    pub fn new(grid: [[u8; 9]; 9]) -> Self {
        Puzzle { grid }
    }

    /// Get the size of the puzzle (always 9)
    pub fn size(&self) -> usize {
        9
    }

    /// Get the value at a specific position
    pub fn get(&self, row: usize, col: usize) -> u8 {
        self.grid[row][col]
    }

    /// Set the value at a specific position
    pub fn set(&mut self, row: usize, col: usize, val: u8) {
        self.grid[row][col] = val;
    }

    /// Get the grid as a 9x9 array - PROVIDED
    pub fn as_grid(&self) -> &[[u8; 9]; 9] {
        &self.grid
    }

    /// Get the grid as a mutable 9x9 array - PROVIDED
    pub fn as_grid_mut(&mut self) -> &mut [[u8; 9]; 9] {
        &mut self.grid
    }
}

impl fmt::Display for Puzzle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for row in &self.grid {
            for &val in row {
                write!(f, "{}", val)?;
            }
            writeln!(f)?;
        }
        Ok(())
    }
}

/// Core solver trait - implement this!
pub trait Solver {
    /// Solve a puzzle in-place. Return true if solved, false if unsolvable.
    fn solve(&mut self, puzzle: &mut Puzzle) -> bool;

    /// Optional: Return true if your solver supports this puzzle size
    fn supports_size(&self, size: usize) -> bool {
        size == 9 // By default, only support 9x9
    }
}

/// Loader trait for reading puzzles from various sources
pub trait Loader {
    /// Load puzzles from a reader
    fn load<R: BufRead>(&mut self, reader: R) -> Result<Box<dyn Iterator<Item = Puzzle>>, String>;
}

/// Main engine that coordinates loading and solving
///
/// This is a simple container that calls into your `process_impl` function.
/// You don't need to modify this - just implement `process_impl` in solver.rs.
pub struct SudokuEngine;

impl SudokuEngine {
    /// Create a new engine instance
    pub fn new() -> Self {
        SudokuEngine
    }

    /// Process puzzles from input according to the specified mode
    ///
    /// This method calls your implementation in src/solver.rs
    pub fn process<R: BufRead>(&mut self, input: R, config: ProcessConfig) -> ProcessResult {
        crate::solver::process_impl(input, config)
    }
}

impl Default for SudokuEngine {
    fn default() -> Self {
        Self::new()
    }
}

/// Configuration for processing puzzles
///
/// # Example
/// ```ignore
/// let config = ProcessConfig {
///     mode: ProcessMode::SolveAll,
/// };
/// ```
pub struct ProcessConfig {
    pub mode: ProcessMode,
}

/// Different processing modes
///
/// Controls how many puzzles to process and when to stop.
///
/// # Example
/// ```ignore
/// // Process all puzzles
/// let mode1 = ProcessMode::SolveAll;
///
/// // Process first 5 puzzles only
/// let mode2 = ProcessMode::FirstN(5);
/// ```
pub enum ProcessMode {
    /// Solve all puzzles in the input
    SolveAll,
    /// Solve only the first N puzzles
    FirstN(usize),
}

/// Results from processing a batch of puzzles
///
/// Contains both the individual puzzle results and aggregate statistics.
///
/// # Example Structure
/// ```ignore
/// use std::collections::HashMap;
///
/// // After processing puzzles, you would construct:
/// let result = ProcessResult {
///     results: vec![
///         // Each entry is (original_puzzle, outcome)
///         (original_puzzle1, SolveOutcome::Solved(solved_puzzle1)),
///         (original_puzzle2, SolveOutcome::Unsolvable),
///     ],
///     stats: SolveStats {
///         puzzles_attempted: 2,
///         puzzles_solved: 1,
///         custom_stats: HashMap::new(),  // Usually empty for basic implementation
///     },
/// };
/// ```
pub struct ProcessResult {
    /// Vector of (original_puzzle, outcome) pairs
    pub results: Vec<(Puzzle, SolveOutcome)>,
    /// Aggregate statistics about the processing run
    pub stats: SolveStats,
}

/// Outcome of solving a single puzzle
#[derive(Debug, PartialEq)]
pub enum SolveOutcome {
    /// Puzzle was successfully solved (contains the solution)
    Solved(Puzzle),
    /// Puzzle has no valid solution
    Unsolvable,
    /// Solver doesn't support this puzzle size
    Unsupported,
}

/// Statistics about the solving process
///
/// Tracks performance metrics across a batch of puzzles.
///
/// # Example
/// ```ignore
/// use std::collections::HashMap;
///
/// let stats = SolveStats {
///     puzzles_attempted: 10,
///     puzzles_solved: 8,
///     custom_stats: HashMap::new(),  // Optional - for extra credit
/// };
/// ```
pub struct SolveStats {
    /// Number of puzzles attempted
    pub puzzles_attempted: usize,
    /// Number of puzzles successfully solved
    pub puzzles_solved: usize,
    /// Optional custom statistics (for extra credit - can be empty)
    pub custom_stats: HashMap<String, f64>,
}

// Re-export modules
pub mod loader;
pub mod solver;
pub mod utils;

// Re-export key types for convenience
pub use solver::solve_batch;
pub use solver::SudokuSolver;
