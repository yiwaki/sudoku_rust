//! Bitmap representation of a set of digits.

/// Set of digits, in which bit `n - 1` represents the digit `n`.
///
/// The same type is used for the cells of a matrix in integer form, so it must
/// match the dtype of the NumPy arrays in the Python API (uint16).
pub type Bitmap = u16;

/// Number of bits in use, one for each digit.
pub const BITMAP_DIGIT: usize = 9;
/// Bitmap with all the digits set.
pub const FULL_BIT: Bitmap = (1 << BITMAP_DIGIT) - 1;

/// Iterator over the set bits of a bitmap, from high to low.
pub struct ForEachBit {
    /// Bits that have not been returned yet.
    rest: Bitmap,
}

impl ForEachBit {
    /// Create an iterator over the bits of `bitmap`, ignoring those outside [`FULL_BIT`].
    pub fn new(bitmap: Bitmap) -> Self {
        ForEachBit {
            rest: bitmap & FULL_BIT,
        }
    }
}

impl Iterator for ForEachBit {
    type Item = Bitmap;

    /// Return the highest remaining bit as a single-bit bitmap, not as a bit position.
    fn next(&mut self) -> Option<Self::Item> {
        // `checked_ilog2` returns `None` for 0, which ends the iteration.
        self.rest.checked_ilog2().map(|digit| {
            let bit = 1 << digit;
            self.rest &= !bit;
            bit
        })
    }
}

#[cfg(test)]
#[path = "../../../tests/rust/bitmap.rs"]
mod tests;
