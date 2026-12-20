use super::*;

#[test]
// Bits are returned one by one from high to low, and an empty bitmap has none.
fn split_single_bit_test() {
    let v = ForEachBit::new(0b000_000_000).next();
    assert_eq!(v, None);

    let bits = ForEachBit::new(0b100_100_101).collect::<Vec<Bitmap>>();
    assert_eq!(bits, [256, 32, 4, 1]);

    let bits = ForEachBit::new(FULL_BIT).collect::<Vec<Bitmap>>();
    assert_eq!(bits, [256, 128, 64, 32, 16, 8, 4, 2, 1]);
}
