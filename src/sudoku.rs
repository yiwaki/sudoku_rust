pub mod matrix;
use matrix::{BLOCK_TYPES, NUM_OF_CELLS, bitmap};

impl matrix::Matrix {
    fn prune_in_blocks_including(
        &self,
        pivot: matrix::Address,
        target_bit: bitmap::Bitmap,
    ) -> Option<Self> {
        //! Prune the matrix by setting off the target bit from the bitmap of cells
        //! in the same row, column and square as the pivot cell.
        let mut x = self.clone();
        x[pivot] = target_bit;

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

    fn sudoku_solver(self, cell_no: usize) -> Option<Self> {
        //! cell_no is the index of the cell to be solved, in row-major order
        if cell_no >= NUM_OF_CELLS {
            return Some(self);
        }

        let pivot = matrix::cell_no_to_addr(cell_no);

        bitmap::ForEachBit::new(self[pivot]).find_map(|target_bit| {
            self.prune_in_blocks_including(pivot, target_bit)
                .and_then(|pruned| pruned.sudoku_solver(cell_no + 1))
        })
    }

    pub fn solve(&self) -> Option<Self> {
        //! Solve the puzzle given in integer form (0 = empty cell).
        //! Returns None if it has no solution.
        self.int_to_bitmap()
            .sudoku_solver(0)
            .map(|solution| solution.bitmap_to_int())
    }

    pub fn check(&self) -> bool {
        //! Check if the matrix is a valid solution of Sudoku.
        let x = self.int_to_bitmap();

        // An empty cell becomes FULL_BIT, so it must be rejected before taking unions.
        x.iter().flatten().all(|cell| cell.count_ones() == 1)
            && BLOCK_TYPES.iter().all(|block_type| {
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
