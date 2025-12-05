//! Utility functions - YOU IMPLEMENT THESE!

use crate::Puzzle;

/// Check if a puzzle is completely filled (no zeros)
pub fn is_complete(puzzle: &Puzzle) -> bool {
    puzzle
        .as_grid()
        .iter() //iterate over the rows
        .flatten() // flatten into a 1D array
        .all(|&cell| cell != 0) // return all cells are not zero
}

/// Check if a puzzle is valid (no conflicts, but may be incomplete)
pub fn is_valid(puzzle: &Puzzle) -> bool {
    let grid = puzzle.as_grid();

    // Check rows
    for row in grid {
        if !is_valid_group(&row[..]) {
            return false;
        }
    }

    // Check columns
    for col in 0..9 {
        let mut column = [0u8; 9];
        for row in 0..9 {
            column[row] = grid[row][col];
        }
        if !is_valid_group(&column) {
            return false;
        }
    }

    // Check 3x3 boxes
    for box_row in 0..3 {
        for box_col in 0..3 {
            let mut box_vals = Vec::new();
            for row in 0..3 {
                for col in 0..3 {
                    box_vals.push(grid[box_row * 3 + row][box_col * 3 + col]);
                }
            }
            if !is_valid_group(&box_vals) {
                return false;
            }
        }
    }

    true
}

fn is_valid_group(group: &[u8]) -> bool {
    let mut seen = [false; 10]; // 0-9
    for &val in group {
        if val != 0 {
            if seen[val as usize] {
                return false; // Duplicate found
            }
            seen[val as usize] = true;
        }
    }
    true
}

/// Find the first empty cell (containing 0) in the puzzle
pub fn find_empty_cell(puzzle: &Puzzle) -> Option<(usize, usize)> {
    let grid = puzzle.as_grid();

    for (row_idx, row) in grid.iter().enumerate() {
        if let Some(col_idx) = row.iter().position(|&cell| cell == 0) {
            return Some((row_idx, col_idx));
        }
    }

    None
}

/// Check if placing a value at (row, col) is valid
pub fn is_valid_move(puzzle: &Puzzle, row: usize, col: usize, val: u8) -> bool {
    let grid = puzzle.as_grid();

    if val == 0 || val > 9 {
        return false;
    } // Only allow 1-9

    // ROW CONSTRAINT: The value doesn't appear in the same row
    if grid[row].iter().any(|&cell| cell == val) {
        return false;
    }

    // COLUMN CONSTRAINT: The value doesn't appear in the same column
    if grid.iter().any(|r| r[col] == val) {
        return false;
    }

    // BOX CONSTRAINT: The value doesn't appear in the same 3x3 box
    let box_row = (row / 3) * 3;
    let box_col = (col / 3) * 3;

    for r in box_row..box_row + 3 {
        for c in box_col..box_col + 3 {
            if grid[r][c] == val {
                return false;
            }
        }
    }

    // All checks pass
    true
}
