//! Tests for solving individual puzzles

use sudoku_solver::utils::is_valid;
use sudoku_solver::{Puzzle, Solver, SudokuSolver};

fn check_solution(original: &Puzzle, solution: &Puzzle) -> bool {
    // Verify solution is valid and matches original clues
    if !is_valid(solution) {
        return false;
    }

    let orig = original.as_grid();
    let sol = solution.as_grid();

    for i in 0..9 {
        for j in 0..9 {
            if orig[i][j] != 0 && orig[i][j] != sol[i][j] {
                return false;
            }
            if sol[i][j] == 0 {
                return false;
            }
        }
    }
    true
}

#[test]
fn test_solve_easy_1() {
    let mut puzzle = Puzzle::new([
        [5, 3, 0, 0, 7, 0, 0, 0, 0],
        [6, 0, 0, 1, 9, 5, 0, 0, 0],
        [0, 9, 8, 0, 0, 0, 0, 6, 0],
        [8, 0, 0, 0, 6, 0, 0, 0, 3],
        [4, 0, 0, 8, 0, 3, 0, 0, 1],
        [7, 0, 0, 0, 2, 0, 0, 0, 6],
        [0, 6, 0, 0, 0, 0, 2, 8, 0],
        [0, 0, 0, 4, 1, 9, 0, 0, 5],
        [0, 0, 0, 0, 8, 0, 0, 7, 9],
    ]);

    let original = puzzle.clone();
    let mut solver = SudokuSolver::new();

    assert!(solver.solve(&mut puzzle));
    assert!(check_solution(&original, &puzzle));
}

#[test]
fn test_solve_easy_2() {
    let mut puzzle = Puzzle::new([
        [0, 0, 3, 0, 2, 0, 6, 0, 0],
        [9, 0, 0, 3, 0, 5, 0, 0, 1],
        [0, 0, 1, 8, 0, 6, 4, 0, 0],
        [0, 0, 8, 1, 0, 2, 9, 0, 0],
        [7, 0, 0, 0, 0, 0, 0, 0, 8],
        [0, 0, 6, 7, 0, 8, 2, 0, 0],
        [0, 0, 2, 6, 0, 9, 5, 0, 0],
        [8, 0, 0, 2, 0, 3, 0, 0, 9],
        [0, 0, 5, 0, 1, 0, 3, 0, 0],
    ]);

    let original = puzzle.clone();
    let mut solver = SudokuSolver::new();

    assert!(solver.solve(&mut puzzle));
    assert!(check_solution(&original, &puzzle));
}

#[test]
fn test_solve_easy_3() {
    let mut puzzle = Puzzle::new([
        [2, 0, 0, 0, 8, 0, 3, 0, 0],
        [0, 6, 0, 0, 7, 0, 0, 8, 4],
        [0, 3, 0, 5, 0, 0, 2, 0, 9],
        [0, 0, 0, 1, 0, 5, 4, 0, 8],
        [0, 0, 0, 0, 0, 0, 0, 0, 0],
        [4, 0, 2, 7, 0, 6, 0, 0, 0],
        [3, 0, 1, 0, 0, 7, 0, 4, 0],
        [7, 2, 0, 0, 4, 0, 0, 6, 0],
        [0, 0, 4, 0, 1, 0, 0, 0, 3],
    ]);

    let original = puzzle.clone();
    let mut solver = SudokuSolver::new();

    assert!(solver.solve(&mut puzzle));
    assert!(check_solution(&original, &puzzle));
}

#[test]
fn test_solve_easy_4() {
    let mut puzzle = Puzzle::new([
        [0, 0, 0, 2, 6, 0, 7, 0, 1],
        [6, 8, 0, 0, 7, 0, 0, 9, 0],
        [1, 9, 0, 0, 0, 4, 5, 0, 0],
        [8, 2, 0, 1, 0, 0, 0, 4, 0],
        [0, 0, 4, 6, 0, 2, 9, 0, 0],
        [0, 5, 0, 0, 0, 3, 0, 2, 8],
        [0, 0, 9, 3, 0, 0, 0, 7, 4],
        [0, 4, 0, 0, 5, 0, 0, 3, 6],
        [7, 0, 3, 0, 1, 8, 0, 0, 0],
    ]);

    let original = puzzle.clone();
    let mut solver = SudokuSolver::new();

    assert!(solver.solve(&mut puzzle));
    assert!(check_solution(&original, &puzzle));
}

#[test]
fn test_solve_easy_5() {
    let mut puzzle = Puzzle::new([
        [1, 0, 0, 4, 8, 9, 0, 0, 6],
        [7, 3, 0, 0, 0, 0, 0, 4, 0],
        [0, 0, 0, 0, 0, 1, 2, 9, 5],
        [0, 0, 7, 1, 2, 0, 6, 0, 0],
        [5, 0, 0, 7, 0, 3, 0, 0, 8],
        [0, 0, 6, 0, 9, 5, 7, 0, 0],
        [9, 1, 4, 6, 0, 0, 0, 0, 0],
        [0, 2, 0, 0, 0, 0, 0, 3, 7],
        [8, 0, 0, 5, 1, 2, 0, 0, 4],
    ]);

    let original = puzzle.clone();
    let mut solver = SudokuSolver::new();

    assert!(solver.solve(&mut puzzle));
    assert!(check_solution(&original, &puzzle));
}

#[test]
fn test_solve_medium_1() {
    let mut puzzle = Puzzle::new([
        [0, 2, 0, 6, 0, 8, 0, 0, 0],
        [5, 8, 0, 0, 0, 9, 7, 0, 0],
        [0, 0, 0, 0, 4, 0, 0, 0, 0],
        [3, 7, 0, 0, 0, 0, 5, 0, 0],
        [6, 0, 0, 0, 0, 0, 0, 0, 4],
        [0, 0, 8, 0, 0, 0, 0, 1, 3],
        [0, 0, 0, 0, 2, 0, 0, 0, 0],
        [0, 0, 9, 8, 0, 0, 0, 3, 6],
        [0, 0, 0, 3, 0, 6, 0, 9, 0],
    ]);

    let original = puzzle.clone();
    let mut solver = SudokuSolver::new();

    assert!(solver.solve(&mut puzzle));
    assert!(check_solution(&original, &puzzle));
}

#[test]
fn test_solve_medium_2() {
    let mut puzzle = Puzzle::new([
        [0, 0, 0, 6, 0, 0, 4, 0, 0],
        [7, 0, 0, 0, 0, 3, 6, 0, 0],
        [0, 0, 0, 0, 9, 1, 0, 8, 0],
        [0, 0, 0, 0, 0, 0, 0, 0, 0],
        [0, 5, 0, 1, 8, 0, 0, 0, 3],
        [0, 0, 0, 3, 0, 6, 0, 4, 5],
        [0, 4, 0, 2, 0, 0, 0, 6, 0],
        [9, 0, 3, 0, 0, 0, 0, 0, 0],
        [0, 2, 0, 0, 0, 0, 1, 0, 0],
    ]);

    let original = puzzle.clone();
    let mut solver = SudokuSolver::new();

    assert!(solver.solve(&mut puzzle));
    assert!(check_solution(&original, &puzzle));
}

#[test]
fn test_solve_medium_3() {
    let mut puzzle = Puzzle::new([
        [2, 0, 0, 3, 0, 0, 0, 0, 0],
        [8, 0, 4, 0, 6, 2, 0, 0, 3],
        [0, 1, 3, 8, 0, 0, 2, 0, 0],
        [0, 0, 0, 0, 2, 0, 3, 9, 0],
        [5, 0, 7, 0, 0, 0, 6, 2, 1],
        [0, 3, 2, 0, 0, 6, 0, 0, 0],
        [0, 2, 0, 0, 0, 9, 1, 4, 0],
        [6, 0, 1, 2, 5, 0, 8, 0, 9],
        [0, 0, 0, 0, 0, 1, 0, 0, 2],
    ]);

    let original = puzzle.clone();
    let mut solver = SudokuSolver::new();

    assert!(solver.solve(&mut puzzle));
    assert!(check_solution(&original, &puzzle));
}

#[test]
fn test_solve_medium_4() {
    let mut puzzle = Puzzle::new([
        [0, 3, 0, 0, 7, 0, 0, 0, 0],
        [6, 0, 0, 1, 9, 5, 0, 0, 0],
        [0, 9, 8, 0, 0, 0, 0, 6, 0],
        [8, 0, 0, 0, 6, 0, 0, 0, 0],
        [4, 0, 0, 8, 0, 0, 0, 0, 1],
        [0, 0, 0, 0, 2, 0, 0, 0, 0],
        [0, 6, 0, 0, 0, 0, 2, 8, 0],
        [0, 0, 0, 4, 1, 9, 0, 0, 5],
        [0, 0, 0, 0, 0, 0, 0, 7, 0],
    ]);

    let original = puzzle.clone();
    let mut solver = SudokuSolver::new();

    assert!(solver.solve(&mut puzzle));
    assert!(check_solution(&original, &puzzle));
}

#[test]
fn test_solve_medium_5() {
    let mut puzzle = Puzzle::new([
        [5, 0, 0, 0, 0, 0, 0, 0, 0],
        [0, 0, 0, 0, 0, 5, 0, 8, 0],
        [0, 0, 8, 0, 0, 0, 0, 0, 0],
        [0, 0, 0, 0, 6, 0, 0, 0, 3],
        [0, 0, 0, 8, 0, 3, 0, 0, 1],
        [7, 0, 0, 0, 2, 0, 0, 0, 0],
        [0, 6, 0, 0, 0, 0, 2, 0, 0],
        [0, 0, 0, 4, 1, 0, 0, 0, 5],
        [0, 0, 0, 0, 8, 0, 0, 7, 9],
    ]);

    let original = puzzle.clone();
    let mut solver = SudokuSolver::new();

    assert!(solver.solve(&mut puzzle));
    assert!(check_solution(&original, &puzzle));
}

#[test]
fn test_solve_hard_1() {
    let mut puzzle = Puzzle::new([
        [0, 0, 0, 0, 0, 0, 0, 0, 0],
        [0, 0, 0, 0, 0, 3, 0, 8, 5],
        [0, 0, 1, 0, 2, 0, 0, 0, 0],
        [0, 0, 0, 5, 0, 7, 0, 0, 0],
        [0, 0, 4, 0, 0, 0, 1, 0, 0],
        [0, 9, 0, 0, 0, 0, 0, 0, 0],
        [5, 0, 0, 0, 0, 0, 0, 7, 3],
        [0, 0, 2, 0, 1, 0, 0, 0, 0],
        [0, 0, 0, 0, 4, 0, 0, 0, 9],
    ]);

    let original = puzzle.clone();
    let mut solver = SudokuSolver::new();

    assert!(solver.solve(&mut puzzle));
    assert!(check_solution(&original, &puzzle));
}

#[test]
fn test_solve_hard_2() {
    let mut puzzle = Puzzle::new([
        [8, 0, 0, 0, 0, 0, 0, 0, 0],
        [0, 0, 3, 6, 0, 0, 0, 0, 0],
        [0, 7, 0, 0, 9, 0, 2, 0, 0],
        [0, 5, 0, 0, 0, 7, 0, 0, 0],
        [0, 0, 0, 0, 4, 5, 7, 0, 0],
        [0, 0, 0, 1, 0, 0, 0, 3, 0],
        [0, 0, 1, 0, 0, 0, 0, 6, 8],
        [0, 0, 8, 5, 0, 0, 0, 1, 0],
        [0, 9, 0, 0, 0, 0, 4, 0, 0],
    ]);

    let original = puzzle.clone();
    let mut solver = SudokuSolver::new();

    assert!(solver.solve(&mut puzzle));
    assert!(check_solution(&original, &puzzle));
}

#[test]
fn test_solve_hard_3() {
    let mut puzzle = Puzzle::new([
        [0, 0, 5, 3, 0, 0, 0, 0, 0],
        [8, 0, 0, 0, 0, 0, 0, 2, 0],
        [0, 7, 0, 0, 1, 0, 5, 0, 0],
        [4, 0, 0, 0, 0, 5, 3, 0, 0],
        [0, 1, 0, 0, 7, 0, 0, 0, 6],
        [0, 0, 3, 2, 0, 0, 0, 8, 0],
        [0, 6, 0, 5, 0, 0, 0, 0, 9],
        [0, 0, 4, 0, 0, 0, 0, 3, 0],
        [0, 0, 0, 0, 0, 9, 7, 0, 0],
    ]);

    let original = puzzle.clone();
    let mut solver = SudokuSolver::new();

    assert!(solver.solve(&mut puzzle));
    assert!(check_solution(&original, &puzzle));
}
