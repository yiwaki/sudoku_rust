pub type Bitmap = u16;

pub const BITMAP_DIGIT: usize = 9;
pub const FULL_BIT: Bitmap = (1 << BITMAP_DIGIT) - 1;

/// Iterator over the set bits of a bitmap, from high to low
pub struct ForEachBit {
    rest: Bitmap,
}

impl ForEachBit {
    pub fn new(bitmap: Bitmap) -> Self {
        ForEachBit {
            rest: bitmap & FULL_BIT,
        }
    }
}

impl Iterator for ForEachBit {
    type Item = Bitmap;

    fn next(&mut self) -> Option<Self::Item> {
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
