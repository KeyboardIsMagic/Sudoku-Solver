# Sudoku Solver - High-Performance Rust Implementation

A blazing-fast Sudoku solver using a hybrid Constraint Propagation + Dancing Links (DLX) approach. This implementation won **1st place** in a university programming competition, beating all participants including professors.

## Performance

Achieved maximum performance tier on all benchmarks (single-threaded):

| Category | Puzzles | Time |
|----------|---------|------|
| Easy | 5 | 3µs |
| Medium | 5 | 44µs |
| Hard | 3 | 180µs |
| Batch | 1000 | 20ms |

## Algorithm

### Hybrid Approach

The solver uses a two-phase strategy to minimize overhead while handling all difficulty levels:

**1. Constraint Propagation (CP)** - Fast for easy/medium puzzles
- Naked singles detection - cells with only one valid candidate
- Hidden singles detection - digits that can only go in one cell within a row/column/box
- Bitmask-based candidate tracking for O(1) constraint checks

**2. Dancing Links (DLX)** - For harder puzzles requiring search
- Exact cover formulation with 324 constraint columns
- Algorithm X with MRV (Minimum Remaining Values) heuristic
- Compile-time precomputed constraint index tables

### Why Hybrid?

DLX has initialization overhead (~2-3µs) that makes it slower than pure constraint propagation for simpler puzzles. The solver attempts CP first, and only falls back to DLX when the puzzle requires backtracking search.

## Usage

```bash
# Build in release mode (required for benchmarks)
cargo build --release

# Run solver on a puzzle file
cargo run --release -- puzzles/sample.txt

# Run all tests
cargo test

# Run performance benchmarks
cargo bench
```

## Performance Optimizations

- **Compile-time computation**: Box ID lookup table and DLX constraint indices computed at compile time using `const` evaluation
- **Bitmask operations**: Row/column/box constraints tracked as `u16` bitmasks for O(1) candidate checks
- **Flat array representation**: 81-element array instead of 9x9 for better cache locality
- **Inline hot paths**: Critical functions marked `#[inline(always)]`
- **Memory efficiency**: Stack-allocated DLX arrays, no heap allocations during solving
- **Release optimizations**: LTO enabled, single codegen unit

## Project Structure

```
src/
├── lib.rs      # Core API: Puzzle, Solver trait, types
├── solver.rs   # Hybrid CP+DLX solver implementation (893 lines)
├── loader.rs   # Puzzle file parser
├── utils.rs    # Validation utilities
└── main.rs     # CLI runner
tests/
├── unit_tests.rs        # Utility function tests
├── solve_tests.rs       # Easy/medium/hard puzzle solving tests
└── integration_tests.rs # Full pipeline tests
benches/
└── solver_benchmarks.rs # Criterion benchmarks
puzzles/                 # Test puzzle files
```

## Puzzle Format

Standard Sudoku format - one puzzle per line, 81 digits where 0 represents empty:

```
530070000600195000098000060800060003400803001700020006060000280000419005000080079
```

Lines starting with `#` are treated as comments.

## Technical Details

### Constraint Propagation State
```rust
row_mask: [u16; 9]  // bit (1 << digit) set if digit present in row
col_mask: [u16; 9]  // bit (1 << digit) set if digit present in column
box_mask: [u16; 9]  // bit (1 << digit) set if digit present in box
grid: [u8; 81]      // flat grid representation
```

### DLX Exact Cover Formulation
- **324 columns**: 81 cell constraints + 81 row-digit + 81 column-digit + 81 box-digit
- **729 possible rows**: Each (cell, digit) combination
- **4 nodes per row**: One for each constraint the placement satisfies

## Resources

- [Dancing Links - Knuth](https://arxiv.org/abs/cs/0011047)
- [Sudoku Solving Algorithms](https://en.wikipedia.org/wiki/Sudoku_solving_algorithms)
- [Exact Cover Problem](https://en.wikipedia.org/wiki/Exact_cover)
