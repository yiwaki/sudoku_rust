//! Sudoku solver based on backtracking with candidate elimination.
//!
//! While solving, each cell holds a bitmap of its remaining candidates instead
//! of a digit. Fixing a cell removes its digit from all the cells that share a
//! block with it, and a branch is abandoned as soon as a cell has no candidates.

pub mod matrix;
use matrix::{BLOCK_TYPES, NUM_OF_CELLS, bitmap};

impl matrix::Matrix {
    /// Fix the pivot cell to the target bit, and remove that bit from the
    /// candidates of the other cells in the same row, column and square.
    ///
    /// Returns the pruned copy, or `None` if a cell is left with no candidates.
    fn prune_in_blocks_including(
        &self,
        pivot: matrix::Address,
        target_bit: bitmap::Bitmap,
    ) -> Option<Self> {
        let mut x = self.clone();
        x[pivot] = target_bit;

        // `None` stops both loops as soon as a contradiction is found.
        BLOCK_TYPES.iter().try_for_each(|block_type| {
            let block_no = matrix::addr_to_block_no(block_type, pivot);

            matrix::block_addrs(block_type, block_no)
                .filter(|&addr| addr != pivot)
                .try_for_each(|addr| {
                    x[addr] &= !target_bit;
                    (x[addr] != 0).then_some(())
                })
        })?;

        Some(x)
    }

    /// Solve the cells from `cell_no` onward by depth-first search.
    ///
    /// `cell_no` is the index of the cell to be solved, in row-major order.
    /// The matrix must be in bitmap form, with all the preceding cells fixed.
    /// Returns the first solution found, or `None` if there is none.
    fn sudoku_solver(self, cell_no: usize) -> Option<Self> {
        // All the cells have been fixed without contradiction.
        if cell_no >= NUM_OF_CELLS {
            return Some(self);
        }

        let pivot = matrix::cell_no_to_addr(cell_no);

        // Try each candidate, and backtrack when it leads to a dead end.
        // A given cell has only one candidate, so it needs no special handling.
        bitmap::ForEachBit::new(self[pivot]).find_map(|target_bit| {
            self.prune_in_blocks_including(pivot, target_bit)
                .and_then(|pruned| pruned.sudoku_solver(cell_no + 1))
        })
    }

    /// Solve the puzzle given in integer form (0 = empty cell).
    ///
    /// Returns the solution in integer form, or `None` if it has no solution.
    /// If there is more than one solution, the first one found is returned.
    pub fn solve(&self) -> Option<Self> {
        self.int_to_bitmap()
            .sudoku_solver(0)
            .map(|solution| solution.bitmap_to_int())
    }

    /// Check if the matrix, given in integer form, is a valid solution of Sudoku.
    ///
    /// Every cell must be filled, and every row, column and square must contain
    /// all the digits.
    pub fn check(&self) -> bool {
        let x = self.int_to_bitmap();

        // An empty cell becomes FULL_BIT, so it must be rejected before taking unions.
        x.iter().flatten().all(|cell| cell.count_ones() == 1)
            && BLOCK_TYPES.iter().all(|block_type| {
                // A block has as many cells as there are digits, so if the
                // union has all the digits, none of them is repeated.
                (0..matrix::MATRIX_SIZE).all(|block_no| {
                    matrix::block_addrs(block_type, block_no).fold(0, |acc, addr| acc | x[addr])
                        == bitmap::FULL_BIT
                })
            })
    }
}

#[cfg(test)]
#[path = "../tests/rust/sudoku.rs"]
mod tests;
