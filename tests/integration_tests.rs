//! Integration tests for the complete pipeline

use std::io::Cursor;
use sudoku_solver::{ProcessConfig, ProcessMode, SolveOutcome, Solver, SudokuEngine, SudokuSolver};

#[test]
fn test_load_and_solve_file() {
    let puzzle_data = "\
# Test batch of puzzles
530070000600195000098000060800060003400803001700020006060000280000419005000080079
003020600900305001001806400008102900700000008006708200002609500800203009005010300
200080300060070084030500209000105408000000000402706000301007040720040060004010003
000000000000000000000000000000000000000000000000000000000000000000000000000000000
";

    let mut engine = SudokuEngine::new();
    let config = ProcessConfig {
        mode: ProcessMode::SolveAll,
    };

    let result = engine.process(Cursor::new(puzzle_data), config);

    // Should attempt 4 puzzles (including the empty one)
    assert_eq!(result.stats.puzzles_attempted, 4);
    // Should solve at least 3 (the empty one might be considered solved or unsolvable)
    assert!(result.stats.puzzles_solved >= 3);

    // Check that results are properly categorized
    for (puzzle, outcome) in &result.results {
        match outcome {
            SolveOutcome::Solved(solution) => {
                // Solution should be complete
                use sudoku_solver::utils::is_complete;
                assert!(is_complete(solution));
            },
            SolveOutcome::Unsolvable => {
                // OK for unsolvable puzzles
            },
            _ => {},
        }
    }
}

#[test]
fn test_process_first_n() {
    let puzzle_data = "\
530070000600195000098000060800060003400803001700020006060000280000419005000080079
003020600900305001001806400008102900700000008006708200002609500800203009005010300
200080300060070084030500209000105408000000000402706000301007040720040060004010003
";

    let mut engine = SudokuEngine::new();
    let config = ProcessConfig {
        mode: ProcessMode::FirstN(2),
    };

    let result = engine.process(Cursor::new(puzzle_data), config);

    // Should only attempt first 2 puzzles
    assert_eq!(result.stats.puzzles_attempted, 2);
    // Should solve both
    assert_eq!(result.stats.puzzles_solved, 2);
}

#[test]
fn test_mixed_difficulty_file() {
    // Mix of easy, medium, and one invalid puzzle
    let puzzle_data = "\
# Easy puzzle
530070000600195000098000060800060003400803001700020006060000280000419005000080079
# Medium puzzle
020608000580009700000040000370000500600000004008000013000020000009800036000306090
# Invalid puzzle (multiple solutions)
000000000000000000000000000000000000000000000000000000000000000000000000000000000
";

    let mut engine = SudokuEngine::new();
    let config = ProcessConfig {
        mode: ProcessMode::SolveAll,
    };

    let result = engine.process(Cursor::new(puzzle_data), config);

    assert_eq!(result.stats.puzzles_attempted, 3);
    // Should solve at least the easy and medium puzzles
    assert!(result.stats.puzzles_solved >= 2);
}

#[test]
fn test_supports_size() {
    let solver = SudokuSolver::new();

    // Solver MUST support 9x9 puzzles
    assert!(solver.supports_size(9), "Solver must support 9x9 puzzles");
}
