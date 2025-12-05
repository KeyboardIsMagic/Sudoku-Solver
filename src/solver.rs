use crate::loader::FileLoader;
use crate::{
    Loader, ProcessConfig, ProcessMode, ProcessResult, Puzzle, SolveOutcome, SolveStats, Solver,
};
use std::collections::HashMap;
use std::io::BufRead;

// Need to use a combinational approach since DLX is has too much overhead for easy/med
// using constraint propagation for easier puzzles then DLX on harder ones

// ------------------------------------------------------------
// Constraint Propagation (faster for easy and medium)
// ------------------------------------------------------------

// Precompute box ID once at compile time
// Find the correct box for a cell at (row, col)
// box_id = (row / 3) * 3 + (col / 3)

// Produces box ID 0-8:
//  0 1 2
//  3 4 5
//  6 7 8

// Precompute all values (81) into a single table at compile time
const BOX_ID: [[usize; 9]; 9] = {
    // init 9x9 table
    let mut table = [[0; 9]; 9];

    // iter through the rows
    let mut r = 0;
    while r < 9 {
        // iter through columns
        let mut c = 0;
        while c < 9 {
            // compute box ID
            // row/3 = (0 || 1 || 2)
            // col/3 = (0 || 1 || 2)
            // ((row/3) * 3) + (col/3) = unique box IDs [0,8]
            table[r][c] = (r / 3) * 3 + (c / 3);

            //next col
            c += 1;
        }
        // next row
        r += 1;
    }
    table
};

// --------------------------------------------------------
// Dancing Links (DLX) exact cover
// --------------------------------------------------------

// ---------- CONSTRAINTS (81 possiblities each) ----------
// Cell:    Only 1 digit per cell
// Row:     Every row must have each digit 1-9 only once
// Column:  Every column must have each digit 1-9 only once
// Box:     Each 3x3 box must have each digit 1-9 only once
// --------------------------------------------------------
// Total = (81 * 4) = 324 columns
// --------------------------------------------------------
const NUM_COLS: usize = 324;

// Max number of candidate rows (cell, digit) pairs
// 81 cells * 9 digits = 729
const NUM_ROWS: usize = 729;

// Max DLX nodes
// - Sparce matrix rep. = Every "1" in the matrix is a node
// - Need: NUM_COL + 1 nodes for column headers + root header
// - Each row has 4 nodes ("1" per constraint)
// - max nodes = header + [(all possible rows) * (4 nodes/row)]
const MAX_NODES: usize = NUM_COLS + 1 + NUM_ROWS * 4;

// Precomputed constraint indices for DLX
// CONSTRAINTS[cell][digit] = [cell_col, row_col, col_col, box_col]

// ----- Col Indices -----
// Cell: col[0,80]
// Row:  col[81,161]  (81 + (row*9) + digit)
// Col:  col[162,242] (162 + (col*9) + digit)
// Box:  col[243,323] (243 + (box*9) + digit)
const CONSTRAINTS: [[[usize; 4]; 9]; 81] = {
    // 81 cells x 9 digits x 4 constraints
    let mut table = [[[0usize; 4]; 9]; 81];

    //iter through cells
    let mut cell = 0;
    while cell < 81 {
        // convert to row/col coords
        let r = cell / 9; // row [0,8]
        let c = cell % 9; // col [0,8]

        // Box index [0,8]
        let b = (r / 3) * 3 + (c / 3);

        // Iter over all digits [0,8] (== [1-9])
        let mut d = 0;
        while d < 9 {
            // each cell must be filled
            table[cell][d][0] = cell;
            // every row/col/box can only have each digit d once
            table[cell][d][1] = 81 + r * 9 + d;
            table[cell][d][2] = 162 + c * 9 + d;
            table[cell][d][3] = 243 + b * 9 + d;

            // next digit
            d += 1;
        }
        // next cell
        cell += 1;
    }
    // return constraints table
    table
};

// State stuff
pub struct SudokuSolver {
    // ----- Constraint propagation state -----
    row_mask: [u16; 9], // bit (1 << digit) is set if the digit is present in that row
    col_mask: [u16; 9], // bit (1 << digit) is set if the digit is present in that col
    box_mask: [u16; 9], // bit (1 << digit) is set if the digit is present in that box
    grid: [u8; 81],     // flat array size[81]: (0 = empty || [1,9] = digit)

    // ----- DLX state -----
    // Array indexed from [0, (MAX_NODES - 1)]
    //  node 0: special header
    //  nodes [1, NUM_COLS]: column header nodes
    //  nodes > NUM_COLS: data nodes
    left: [u16; MAX_NODES],     // Left neighbor in horizontal list
    right: [u16; MAX_NODES],    // right neighbor in horizontal list
    up: [u16; MAX_NODES],       // up neighbor in vertical list
    down: [u16; MAX_NODES],     // down neighbor in vertical list
    col: [u16; MAX_NODES],      // column header index for each node
    row_info: [u16; MAX_NODES], // row info for each node (cell * 9 + digit)
    size: [u16; NUM_COLS],      // number of nodes in each column
    solution: [u16; 81],        // array of row_info entries of the chosen rows
    solution_len: usize,        // current length of the solution (how many rows chosen)
    node_count: usize,          // next unused node index in the dlx arrays (current node count)
}

impl SudokuSolver {
    pub fn new() -> Self {
        SudokuSolver {
            // init all row/col/box/grid to zero
            row_mask: [0; 9],
            col_mask: [0; 9],
            box_mask: [0; 9],
            grid: [0; 81],

            // dlx state (stack allocated)
            // initialized when needed
            left: [0; MAX_NODES],
            right: [0; MAX_NODES],
            up: [0; MAX_NODES],
            down: [0; MAX_NODES],
            col: [0; MAX_NODES],
            row_info: [0; MAX_NODES],
            size: [0; NUM_COLS],
            solution: [0; 81],
            solution_len: 0,
            node_count: 0,
        }
    }

    // ----------------------------------------------
    //      Constraint Propagation Methods
    // ----------------------------------------------

    // Convert Puzzle type to a format with bitmasks
    #[inline(always)]
    fn load_puzzle_cp(&mut self, puzzle: &Puzzle) {
        // reset bitmasks to empty
        self.row_mask = [0; 9];
        self.col_mask = [0; 9];
        self.box_mask = [0; 9];

        //iter through 81 cells
        for row in 0..9 {
            for col in 0..9 {
                // compute flat index for the grid [0,80]
                let idx = row * 9 + col;

                // read the current value
                let val = puzzle.get(row, col);

                // store in grid
                self.grid[idx] = val;

                // if the cell has a digit then update the masks
                if val != 0 {
                    // compute the bit for the digit
                    let bit = 1u16 << val;

                    // mark the digit as used in the row
                    self.row_mask[row] |= bit;

                    //mark the digit as used in the column
                    self.col_mask[col] |= bit;

                    // mark the digit as used in the box
                    self.box_mask[BOX_ID[row][col]] |= bit;
                }
            }
        }
    }

    // copy the grid back into the Puzzle type (called after solving)
    #[inline(always)]
    fn save_puzzle_cp(&self, puzzle: &mut Puzzle) {
        for row in 0..9 {
            for col in 0..9 {
                // convert row/cow to flat index and copy the digit
                puzzle.set(row, col, self.grid[row * 9 + col]);
            }
        }
    }

    // place digit into the grid and update all masks
    #[inline(always)]
    fn set_cell(&mut self, idx: usize, val: u8) {
        // Get index row/col
        let row = idx / 9;
        let col = idx % 9;

        // place digit into grid
        self.grid[idx] = val;

        // create the bitmask for the digit
        let bit = 1u16 << val;

        // mark digit as used in row/col/box
        self.row_mask[row] |= bit;
        self.col_mask[col] |= bit;
        self.box_mask[BOX_ID[row][col]] |= bit;
    }

    // If a cell only has one possible digit as a solution then we place that digit there
    #[inline(always)]
    fn apply_naked_singles(&mut self) -> Option<bool> {
        let mut made_progress = false;

        // iter all cells
        for idx in 0..81 {
            // skip if they already have a digit
            if self.grid[idx] == 0 {
                // convert flat nidex to row/col for mask loopup
                let row = idx / 9;
                let col = idx % 9;
                let box_id = BOX_ID[row][col];

                // combine all digits used in row/col/box
                let used = self.row_mask[row] | self.col_mask[col] | self.box_mask[box_id];

                // candidates are digits that havent been used (restrict to [1,9] via 0x3FE)
                let candidates = (!used) & 0x3FE;

                // check how many candidates remain
                match candidates.count_ones() {
                    // none
                    0 => return None,

                    // only 1 candidate -> place digit
                    1 => {
                        // bit position of the single set bit
                        let val = candidates.trailing_zeros() as u8;

                        // palce digit
                        self.set_cell(idx, val);

                        // we made progress, loop again
                        made_progress = true;
                    },

                    // more than one candidate -> skip
                    _ => {},
                }
            }
        }

        Some(made_progress)
    }

    // For rol/col/box, if a digit can only go in only one cell then put it there
    #[inline(always)]
    fn apply_hidden_singles(&mut self) -> Option<bool> {
        let mut changed = false;

        // ---------- Rows ----------
        for row in 0..9 {
            // what digits are missing
            let mut missing = (!self.row_mask[row]) & 0x3FE;

            // iter over the missing digits
            while missing != 0 {
                let digit = missing.trailing_zeros() as u8; // lowest bit position = next missing digit
                let bit = 1u16 << digit;
                missing &= missing - 1; // clear from missing (x & (x-1))

                let mut last_col = 0;
                let mut count = 0;

                for col in 0..9 {
                    let idx = row * 9 + col;
                    // only empty cells
                    if self.grid[idx] == 0
                        && (self.col_mask[col] & bit) == 0 // digit already used
                        && (self.box_mask[BOX_ID[row][col]] & bit) == 0
                    // digit already used
                    {
                        // valid spot for the digit
                        last_col = col;
                        count += 1;

                        // not hidden single
                        if count > 1 {
                            break;
                        }
                    }
                }

                // no cell can take the digit
                if count == 0 {
                    return None;
                }

                // hidden single, place the digit
                if count == 1 {
                    let idx = row * 9 + last_col;
                    self.set_cell(idx, digit);
                    changed = true;
                }
            }
        }

        // ---------- Columns ----------
        for col in 0..9 {
            let mut missing = (!self.col_mask[col]) & 0x3FE;

            while missing != 0 {
                let digit = missing.trailing_zeros() as u8;
                let bit = 1u16 << digit;
                missing &= missing - 1;

                let mut last_row = 0;
                let mut count = 0;

                for row in 0..9 {
                    let idx = row * 9 + col;
                    if self.grid[idx] == 0
                        && (self.row_mask[row] & bit) == 0
                        && (self.box_mask[BOX_ID[row][col]] & bit) == 0
                    {
                        last_row = row;
                        count += 1;
                        if count > 1 {
                            break;
                        }
                    }
                }

                if count == 0 {
                    return None;
                }

                if count == 1 {
                    let idx = last_row * 9 + col;
                    self.set_cell(idx, digit);
                    changed = true;
                }
            }
        }

        // ---------- Boxes ----------
        for box_id in 0..9 {
            let box_row = (box_id / 3) * 3; // top left row
            let box_col = (box_id % 3) * 3; // top left col

            let mut missing = (!self.box_mask[box_id]) & 0x3FE;

            while missing != 0 {
                let digit = missing.trailing_zeros() as u8;
                let bit = 1u16 << digit;
                missing &= missing - 1;

                let mut last_pos = 0;
                let mut count = 0;

                // iter 3x3
                for dr in 0..3 {
                    for dc in 0..3 {
                        let row = box_row + dr;
                        let col = box_col + dc;
                        let idx = row * 9 + col;

                        if self.grid[idx] == 0
                            && (self.row_mask[row] & bit) == 0
                            && (self.col_mask[col] & bit) == 0
                        {
                            last_pos = idx;
                            count += 1;
                            if count > 1 {
                                break;
                            }
                        }
                    }

                    if count > 1 {
                        break;
                    }
                }

                // no placement
                if count == 0 {
                    return None;
                }

                // yes placement
                if count == 1 {
                    self.set_cell(last_pos, digit);
                    changed = true;
                }
            }
        }

        Some(changed)
    }

    // Check all cells are !=0
    #[inline(always)]
    fn is_grid_complete(&self) -> bool {
        self.grid.iter().all(|&v| v != 0)
    }

    // run constraint propagation until no progress is made
    fn propagate(&mut self) -> Option<bool> {
        loop {
            match self.apply_naked_singles() {
                None => return None,    // no candidate
                Some(true) => continue, // made progress
                Some(false) => {},      // move to hidden singles
            }
            match self.apply_hidden_singles() {
                None => return None,    // no candidate
                Some(true) => continue, // made progress
                Some(false) => break,   // no progress from naked or hidden
            }
        }
        Some(self.is_grid_complete())
    }

    // ----------------------------------------------
    //                  DLX Methods
    // ----------------------------------------------

    // Init DLX with column headers
    #[inline(always)]
    fn init_dlx(&mut self) {
        // reset
        self.size = [0; NUM_COLS];
        self.solution_len = 0;

        // Node 0 is root
        self.left[0] = NUM_COLS as u16; // last column
        self.right[0] = 1; // first column

        // column headers nodes doubly linked list [1, NUM_COLS]
        for c in 1..=NUM_COLS {
            let c16 = c as u16;

            // horizontal links
            self.left[c] = c16 - 1;
            self.right[c] = if c == NUM_COLS { 0 } else { c16 + 1 };

            // vertical links
            self.up[c] = c16;
            self.down[c] = c16;

            // column index for the header itself
            self.col[c] = c16;
        }

        // add nodes after column headers
        self.node_count = NUM_COLS + 1;
    }

    // Add row to the DLX matrix (cell, digit)
    #[inline(always)]
    fn add_row(&mut self, cell: usize, digit: usize) {
        let constraints = &CONSTRAINTS[cell][digit];
        let row_id = (cell * 9 + digit) as u16;
        let first_node = self.node_count as u16; // for circular link

        // 4 constraints
        for i in 0..4 {
            let node = self.node_count; // current node index
            let node16 = node as u16;
            let col = constraints[i] + 1; // col 0 = root

            // horizontal links (circular within the row)
            self.left[node] = first_node + ((i + 3) % 4) as u16;
            self.right[node] = first_node + ((i + 1) % 4) as u16;

            // vertical links (insert at bottom of the col)
            let col_up = self.up[col];

            // new node goes between current bottom and header
            self.up[node] = col_up; // new node up = old bottom
            self.down[node] = col as u16; // new node down = header
            self.down[col_up as usize] = node16; // old bottom down = new node
            self.up[col] = node16; // header up = new node (new bottom)

            // col reference and row id
            self.col[node] = col as u16;
            self.row_info[node] = row_id;
            self.size[col - 1] += 1;

            // next node index
            self.node_count += 1;
        }
    }

    // remove the column header from the header list
    // remove all rows that contain 1 in this column from other columns
    #[inline(always)]
    fn cover(&mut self, col: usize) {
        // remove
        let l = self.left[col] as usize;
        let r = self.right[col] as usize;
        self.right[l] = self.right[col];
        self.left[r] = self.left[col];

        // for each row that has a node in this column, remove the row
        // start from header and go down
        let mut row = self.down[col] as usize;

        // loop until back to header
        while row != col {
            // each node in the row
            let mut node = self.right[row] as usize;

            // traverse right
            while node != row {
                let node_col = self.col[node] as usize;

                // vertical neighbors
                let u = self.up[node] as usize;
                let d = self.down[node] as usize;

                // remove node from its column vert list
                self.down[u] = self.down[node];
                self.up[d] = self.up[node];

                // adjust size and move to the next node in the row
                self.size[node_col - 1] -= 1;
                node = self.right[node] as usize;
            }
            // move to next row in column
            row = self.down[row] as usize;
        }
    }

    // reverse the cover operation (called in reverse order)
    #[inline(always)]
    fn uncover(&mut self, col: usize) {
        // go up instead
        let mut row = self.up[col] as usize;

        while row != col {
            // go left
            let mut node = self.left[row] as usize;

            while node != row {
                let node_col = self.col[node] as usize;

                // vertical neighbors with old values
                let u = self.up[node] as usize;
                let d = self.down[node] as usize;

                // reconnect the node to its column vert list
                // "dance"
                self.down[u] = node as u16;
                self.up[d] = node as u16;

                // restore column size and move previous node in this row
                self.size[node_col - 1] += 1;
                node = self.left[node] as usize;
            }
            // move to previous node in the col
            row = self.up[row] as usize;
        }

        // restore col header to the horizontal list
        let l = self.left[col] as usize;
        let r = self.right[col] as usize;
        self.right[l] = col as u16;
        self.left[r] = col as u16;
    }

    // MRV (Minimum Remaining Values) Heuristic [Algorithm X]
    // Pick the column with the fewest 1's
    #[inline(always)]
    fn choose_column(&self) -> usize {
        // 1st column
        let mut best_col = self.right[0] as usize;
        let mut best_size = self.size[best_col - 1];

        // iter through all uncovered columns
        let mut col = self.right[best_col] as usize;
        while col != 0 {
            let s = self.size[col - 1];

            // pick smallest column size
            if s < best_size {
                best_size = s;
                best_col = col;
                if s <= 1 {
                    break;
                }
            }
            // next
            col = self.right[col] as usize;
        }
        // we got it
        best_col
    }

    // ---------- Algorithm X ----------
    // 1) If all columns are covered = solution
    // 2) Pick a column
    // 3) If column is empty, backtrack
    // 4) For each row in the column:
    //      a) Ubclude row in partial solution
    //      b) Cover rows columns
    //      c) Recurse
    //      d) If recurse failure, uncover and try next row
    // 5) If no row worked, uncover column and backtrack
    // 6) Jesus take the wheel
    fn dlx_search(&mut self) -> bool {
        // base case: root.right == root (solution found)
        if self.right[0] == 0 {
            return true;
        }

        // pick the best column
        let col = self.choose_column();

        // if the column has no rows, this is a deadend branch
        if self.size[col - 1] == 0 {
            return false;
        }

        self.cover(col);

        // Iter over the rows in this column
        let mut row = self.down[col] as usize;
        while row != col {
            // record into solution
            self.solution[self.solution_len] = self.row_info[row];
            self.solution_len += 1;

            // cover all other columns the row touches
            let mut node = self.right[row] as usize;
            while node != row {
                self.cover(self.col[node] as usize);
                node = self.right[node] as usize;
            }

            // recurse to attempt completion
            if self.dlx_search() {
                return true; // solution was found
            }

            // backtrack
            self.solution_len -= 1;
            let mut node = self.left[row] as usize;
            while node != row {
                self.uncover(self.col[node] as usize);
                node = self.left[node] as usize;
            }

            // try the next row in the column
            row = self.down[row] as usize;
        }

        // no solution on this path, uncover and backtrack
        self.uncover(col);
        false
    }

    // Build DLX matrix from current CP state (for remaining empty cells)
    fn load_remaining_dlx(&mut self) {
        self.init_dlx();

        for cell in 0..81 {
            let val = self.grid[cell];
            if val == 0 {
                // Empty cell - add valid candidates only
                let row = cell / 9;
                let col = cell % 9;
                let box_id = BOX_ID[row][col];
                let used = self.row_mask[row] | self.col_mask[col] | self.box_mask[box_id];
                let candidates = (!used) & 0x3FE;

                let mut cands = candidates;
                while cands != 0 {
                    let d = cands.trailing_zeros() as usize - 1;
                    cands &= cands - 1;
                    self.add_row(cell, d);
                }
            } else {
                // Already filled - add the placed digit
                self.add_row(cell, (val - 1) as usize);
            }
        }
    }

    // Apply solution to Puzzle
    fn save_puzzle_dlx(&self, puzzle: &mut Puzzle) {
        for i in 0..self.solution_len {
            let row_info = self.solution[i] as usize;
            let cell = row_info / 9;
            let digit = (row_info % 9) as u8 + 1;
            let r = cell / 9;
            let c = cell % 9;
            puzzle.set(r, c, digit);
        }
    }

    // --------------------------------------------------------
    //                  Hybrid Solver
    // --------------------------------------------------------

    // 1) The idea is to try constraint propagation first, avoiding DLX overhead for easy puzzles
    // 2) If it doesn't solve it fully, then use DLX for the rest of the search
    fn solve_hybrid(&mut self, puzzle: &mut Puzzle) -> bool {
        // ---------- constraint propagation ----------
        self.load_puzzle_cp(puzzle);

        // solution found
        if self.is_grid_complete() {
            return true;
        }

        // Run propagation
        match self.propagate() {
            // solved it
            Some(true) => {
                self.save_puzzle_cp(puzzle);
                return true;
            },
            // unsolvable
            None => return false,
            // can't finish, need DLX help
            Some(false) => {},
        }

        // ---------- Dancing Links Search ----------
        // build dlx matrix from the partitial solved state (including cp deductions)
        self.load_remaining_dlx();

        if self.dlx_search() {
            // solved it
            self.save_puzzle_dlx(puzzle);
            true
        } else {
            // unsolvable
            false
        }
    }

    /// Returns all valid candidate values for a cell.
    ///
    /// Note: This method was a required part of the original assignment interface.
    /// The actual solver uses internal bitmask-based candidate tracking for better performance.
    #[allow(dead_code)]
    fn get_candidates(&self, puzzle: &Puzzle, row: usize, col: usize) -> Vec<u8> {
        let mut used = 0u16;

        // Check row
        for c in 0..9 {
            let v = puzzle.get(row, c);
            if v != 0 {
                used |= 1 << v;
            }
        }

        // Check column
        for r in 0..9 {
            let v = puzzle.get(r, col);
            if v != 0 {
                used |= 1 << v;
            }
        }

        // Check box
        let box_row = (row / 3) * 3;
        let box_col = (col / 3) * 3;
        for r in box_row..box_row + 3 {
            for c in box_col..box_col + 3 {
                let v = puzzle.get(r, c);
                if v != 0 {
                    used |= 1 << v;
                }
            }
        }

        // Convert to Vec
        let mut candidates = Vec::with_capacity(9);
        let available = (!used) & 0x3FE;
        let mut bits = available;
        while bits != 0 {
            candidates.push(bits.trailing_zeros() as u8);
            bits &= bits - 1;
        }
        candidates
    }
}

impl Default for SudokuSolver {
    fn default() -> Self {
        Self::new()
    }
}

impl Solver for SudokuSolver {
    fn solve(&mut self, puzzle: &mut Puzzle) -> bool {
        self.solve_hybrid(puzzle)
    }

    fn supports_size(&self, size: usize) -> bool {
        size == 9
    }
}

/// Process puzzles from input according to the given configuration
pub fn process_impl<R: BufRead>(input: R, config: ProcessConfig) -> ProcessResult {
    let mut loader = FileLoader::new();
    let puzzles = loader.load(input).expect("Failed to load puzzles");

    let mut solver = SudokuSolver::new();
    let mut puzzles_solved = 0;

    // iter limit
    let limit = match config.mode {
        ProcessMode::FirstN(n) => n,
        _ => usize::MAX,
    };

    // pre allocate results vec
    let (size_hint, _) = puzzles.size_hint();
    let mut results = Vec::with_capacity(size_hint.min(limit));

    for puzzle in puzzles.take(limit) {
        let mut working = puzzle.clone();

        let outcome = if !solver.supports_size(working.size()) {
            SolveOutcome::Unsupported
        } else if solver.solve(&mut working) {
            puzzles_solved += 1;
            SolveOutcome::Solved(working)
        } else {
            SolveOutcome::Unsolvable
        };

        results.push((puzzle, outcome));
    }

    let puzzles_attempted = results.len();
    ProcessResult {
        results,
        stats: SolveStats {
            puzzles_attempted,
            puzzles_solved,
            custom_stats: HashMap::new(),
        },
    }
}

/// Solve a batch of puzzles
pub fn solve_batch(puzzles: &[Puzzle]) -> Vec<(Puzzle, SolveOutcome)> {
    let mut solver = SudokuSolver::new();
    puzzles
        .iter()
        .map(|puzzle| {
            let mut working = puzzle.clone();
            let outcome = if !solver.supports_size(puzzle.size()) {
                SolveOutcome::Unsupported
            } else if solver.solve(&mut working) {
                SolveOutcome::Solved(working)
            } else {
                SolveOutcome::Unsolvable
            };
            (puzzle.clone(), outcome)
        })
        .collect()
}
