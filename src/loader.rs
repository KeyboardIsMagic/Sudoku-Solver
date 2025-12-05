//! File loading implementation - FileLoader is PROVIDED, parse_puzzle_line is for YOU to implement

use crate::{Loader, Puzzle};
use std::io::BufRead;

/// Basic file loader for puzzle files (PROVIDED - do not modify)
pub struct FileLoader;

impl FileLoader {
    pub fn new() -> Self {
        FileLoader
    }
}

impl Default for FileLoader {
    fn default() -> Self {
        Self::new()
    }
}

impl Loader for FileLoader {
    fn load<R: BufRead>(&mut self, reader: R) -> Result<Box<dyn Iterator<Item = Puzzle>>, String> {
        let mut puzzles = Vec::new();

        for line in reader.lines() {
            let line = line.map_err(|e| format!("Error reading line: {}", e))?;

            // Skip comments and empty lines
            if line.starts_with('#') || line.trim().is_empty() {
                continue;
            }

            // Parse the puzzle
            let puzzle = parse_puzzle_line(&line)?;
            puzzles.push(puzzle);
        }

        Ok(Box::new(puzzles.into_iter()))
    }
}

/// Parse a single line into a puzzle
pub fn parse_puzzle_line(line: &str) -> Result<Puzzle, String> {
    // Avoid magic numbers
    const SIZE: usize = 9; // Number of rows and columns
    const CELLS: usize = SIZE * SIZE; // Total number of cells (81)

    // Trim whitespace
    let line = line.trim();

    // Ensure the input is exactly 81 chars
    if line.len() != CELLS {
        return Err(format!(
            "Invalid line length: Expected {} characters, got {} instead",
            CELLS,
            line.len()
        ));
    }

    // Create a 9x9 grid initialized to zeros
    let mut grid = [[0u8; SIZE]; SIZE];

    // Iterate through the line as bytes skipping Unicode decoding since only ASCII digits 0-9 are valid
    line.bytes().enumerate().try_for_each(|(i, b)| {
        // Convert ASCII byte '0' - '9' into its numeric value
        let digit: u8 = match b {
            b'0'..=b'9' => b - b'0',
            _ => {
                return Err(format!(
                    "Invalid character '{}' at position {} (Row {}, Col {})",
                    b as char,
                    i,
                    i / SIZE,
                    i % SIZE
                ))
            },
        };

        // Compute grid coordinates
        let row: usize = i / SIZE;
        let col: usize = i % SIZE;
        grid[row][col] = digit;

        Ok(())
    })?;

    // Create and return the puzzle
    Ok(Puzzle::new(grid))
}
