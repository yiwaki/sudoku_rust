use super::*;

#[test]
fn cell_no_to_addr_test() {
    assert_eq!(cell_no_to_addr(0), (0, 0));
    assert_eq!(cell_no_to_addr(5), (0, 5));
    assert_eq!(cell_no_to_addr(80), (8, 8));
}

#[test]
fn addr_to_block_no_test() {
    let addr = (1, 2);
    assert_eq!(addr_to_block_no(&Block::Row, addr), 1);
    assert_eq!(addr_to_block_no(&Block::Column, addr), 2);
    assert_eq!(addr_to_block_no(&Block::Square, addr), 0);
}

#[test]
fn block_range_test() {
    let (row_range, col_range) = block_range(&Block::Row, 4);
    assert_eq!(row_range, 4..5);
    assert_eq!(col_range, 0..MATRIX_SIZE);

    let (row_range, col_range) = block_range(&Block::Column, 4);
    assert_eq!(row_range, 0..MATRIX_SIZE);
    assert_eq!(col_range, 4..5);

    let (row_range, col_range) = block_range(&Block::Square, 4);
    assert_eq!(row_range, 3..6);
    assert_eq!(col_range, 3..6);
}

#[test]
// Square 5 is the rightmost one in the middle row of squares.
fn block_addrs_test() {
    let addrs = block_addrs(&Block::Square, 5).collect::<Vec<Address>>();
    assert_eq!(
        addrs,
        [
            (3, 6),
            (3, 7),
            (3, 8),
            (4, 6),
            (4, 7),
            (4, 8),
            (5, 6),
            (5, 7),
            (5, 8)
        ]
    );
}

#[test]
// The buffer is preserved through `From` and `Deref`.
fn matrix_test() {
    let matrix_buffer: MatrixBuffer = [[1, 2, 3, 4, 5, 6, 7, 8, 9]; 9];
    let matrix: Matrix = matrix_buffer.into();
    assert_eq!(matrix_buffer, *matrix);
}
