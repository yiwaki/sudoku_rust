//! The 9x9 Sudoku matrix, and the mapping between cells and blocks.
//!
//! A "block" is any group of nine cells that must contain each digit once:
//! a row, a column or a 3x3 square. Blocks of each type are numbered 0-8.
//!
//! ```text
//! Matrix of                     Block No. of each block type
//! Cell No.                      Row          Column       Square
//! +--------------------------+  +---------+  +---------+  +---------+
//! | 0  1  2  3  4  5  6  7  8|  |000000000|  |012345678|  |000111222|
//! | 9 10 11 12 13 14 15 16 17|  |111111111|  |012345678|  |000111222|
//! |18 19 20 21 22 23 24 25 26|  |222222222|  |012345678|  |000111222|
//! |27 28 29 30 31 32 33 34 35|  |333333333|  |012345678|  |333444555|
//! |36 37 38 39 40 41 42 43 44|  |444444444|  |012345678|  |333444555|
//! |45 46 47 48 49 50 51 52 53|  |555555555|  |012345678|  |333444555|
//! |54 55 56 57 58 59 60 61 62|  |666666666|  |012345678|  |666777888|
//! |63 64 65 66 67 68 69 70 71|  |777777777|  |012345678|  |666777888|
//! |72 73 74 75 76 77 78 79 80|  |888888888|  |012345678|  |666777888|
//! +--------------------------+  +---------+  +---------+  +---------+
//! ```
//!
//! Address on Matrix: (Row No., Column No.)

pub mod bitmap;
use std::{fmt, ops};

/// Number of rows, of columns, and of cells in a block.
pub const MATRIX_SIZE: usize = 9;
/// Number of rows and of columns in a square.
pub const SQUARE_SIZE: usize = 3;
/// Number of cells in the matrix.
pub const NUM_OF_CELLS: usize = MATRIX_SIZE.pow(2);

/// Type of a block, a group of cells that must contain each digit once.
#[derive(PartialEq, Debug)]
pub enum Block {
    Row,
    Column,
    /// One of the nine 3x3 sub-grids.
    Square,
}

/// All the block types, for iterating over them.
pub const BLOCK_TYPES: [Block; 3] = [Block::Row, Block::Column, Block::Square];

/// Position of a cell: (row number, column number), both 0-based.
pub type Address = (usize, usize);

/// Cell values, indexed by row and then by column.
type MatrixBuffer = [[bitmap::Bitmap; MATRIX_SIZE]; MATRIX_SIZE];

/// Sudoku matrix, whose cells are in one of two forms:
///
/// - Integer form: the digit 1-9, or 0 for an empty cell.
/// - Bitmap form: the set of candidate digits (see [`bitmap::Bitmap`]).
///
/// The type does not record which form is in use, so the caller must keep track
/// of it. Use [`Matrix::int_to_bitmap`] and [`Matrix::bitmap_to_int`] to convert.
#[derive(Clone, PartialEq)]
pub struct Matrix {
    buffer: MatrixBuffer,
}

impl From<MatrixBuffer> for Matrix {
    fn from(x: MatrixBuffer) -> Self {
        Matrix { buffer: x }
    }
}

/// Access a cell by its address, as in `matrix[(row, col)]`.
impl ops::Index<Address> for Matrix {
    type Output = bitmap::Bitmap;
    fn index(&self, addr: Address) -> &Self::Output {
        &self.buffer[addr.0][addr.1]
    }
}

impl ops::IndexMut<Address> for Matrix {
    fn index_mut(&mut self, addr: Address) -> &mut Self::Output {
        &mut self.buffer[addr.0][addr.1]
    }
}

/// Expose the methods of the underlying array, such as `iter` and `map`.
impl ops::Deref for Matrix {
    type Target = MatrixBuffer;
    fn deref(&self) -> &Self::Target {
        &self.buffer
    }
}

/// Print one row per line, with the cells separated by spaces.
impl fmt::Display for Matrix {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for row in self.buffer {
            for cell in row {
                write!(f, "{0} ", cell)?;
            }
            writeln!(f)?;
        }
        Ok(())
    }
}

impl Matrix {
    /// Convert from integer form to bitmap form.
    ///
    /// An empty cell (0) becomes [`bitmap::FULL_BIT`], i.e. any digit is possible.
    /// The values must be between 0 and 9.
    pub fn int_to_bitmap(&self) -> Self {
        self.map(|row| {
            row.map(|col| {
                if col == 0 {
                    bitmap::FULL_BIT
                } else {
                    1 << (col - 1)
                }
            })
        })
        .into()
    }

    /// Convert from bitmap form to integer form.
    ///
    /// [`bitmap::FULL_BIT`] becomes 0 (empty). Any other cell is expected to have
    /// exactly one bit set.
    pub fn bitmap_to_int(&self) -> Self {
        self.map(|row| {
            row.map(|col| {
                if col == bitmap::FULL_BIT {
                    0
                } else {
                    col.trailing_zeros() as bitmap::Bitmap + 1
                }
            })
        })
        .into()
    }
}

/// Convert a cell number (0-80, in row-major order) to its address.
pub fn cell_no_to_addr(cell_no: usize) -> Address {
    (cell_no / MATRIX_SIZE, cell_no % MATRIX_SIZE)
}

/// Number of the block of the given type that contains the cell.
pub fn addr_to_block_no(block_type: &Block, addr: Address) -> usize {
    match block_type {
        Block::Row => addr.0,
        Block::Column => addr.1,
        Block::Square => addr.0 / SQUARE_SIZE * SQUARE_SIZE + addr.1 / SQUARE_SIZE,
    }
}

/// Row range and column range covered by the block.
pub fn block_range(block_type: &Block, block_no: usize) -> (ops::Range<usize>, ops::Range<usize>) {
    match block_type {
        Block::Row => (block_no..block_no + 1, 0..MATRIX_SIZE),
        Block::Column => (0..MATRIX_SIZE, block_no..block_no + 1),
        Block::Square => (
            block_no / SQUARE_SIZE * SQUARE_SIZE
                ..block_no / SQUARE_SIZE * SQUARE_SIZE + SQUARE_SIZE,
            block_no % SQUARE_SIZE * SQUARE_SIZE
                ..block_no % SQUARE_SIZE * SQUARE_SIZE + SQUARE_SIZE,
        ),
    }
}

/// Addresses of all the cells in the block, in row-major order.
pub fn block_addrs(block_type: &Block, block_no: usize) -> impl Iterator<Item = Address> {
    let (row_range, col_range) = block_range(block_type, block_no);
    row_range.flat_map(move |row| col_range.clone().map(move |col| (row, col)))
}

#[cfg(test)]
#[path = "../../tests/rust/matrix.rs"]
mod tests;
