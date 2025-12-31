use crate::puzzle::SIZE;

/// タイルが空白と同じ行または列にあるかどうかを判定
pub fn is_in_same_row_or_col(idx: usize, blank_idx: usize) -> bool {
    let row1 = idx / SIZE;
    let col1 = idx % SIZE;
    let row2 = blank_idx / SIZE;
    let col2 = blank_idx % SIZE;
    row1 == row2 || col1 == col2
}

/// 2つのインデックスが隣接しているかどうかを判定
#[allow(dead_code)]
pub fn is_adjacent(idx1: usize, idx2: usize) -> bool {
    let row1 = idx1 / SIZE;
    let col1 = idx1 % SIZE;
    let row2 = idx2 / SIZE;
    let col2 = idx2 % SIZE;

    let row_diff = (row1 as isize - row2 as isize).abs();
    let col_diff = (col1 as isize - col2 as isize).abs();

    (row_diff == 1 && col_diff == 0) || (row_diff == 0 && col_diff == 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_is_in_same_row_or_col() {
        // 同じ行
        assert!(is_in_same_row_or_col(0, 3)); // (0,0) と (0,3)
        assert!(is_in_same_row_or_col(4, 7)); // (1,0) と (1,3)

        // 同じ列
        assert!(is_in_same_row_or_col(0, 12)); // (0,0) と (3,0)
        assert!(is_in_same_row_or_col(1, 13)); // (0,1) と (3,1)

        // 同じ位置
        assert!(is_in_same_row_or_col(5, 5)); // row1==row2 && col1==col2 なので true

        // 異なる行・列
        assert!(!is_in_same_row_or_col(0, 5)); // (0,0) と (1,1)
        assert!(!is_in_same_row_or_col(2, 9)); // (0,2) と (2,1)
    }

    #[test]
    fn test_is_adjacent() {
        // 隣接
        assert!(is_adjacent(0, 1)); // 水平
        assert!(is_adjacent(0, 4)); // 垂直
        assert!(is_adjacent(5, 6)); // 水平
        assert!(is_adjacent(5, 9)); // 垂直

        // 非隣接
        assert!(!is_adjacent(0, 2)); // 2マス離れている
        assert!(!is_adjacent(0, 8)); // 2マス離れている
        assert!(!is_adjacent(0, 5)); // 斜め
    }
}
