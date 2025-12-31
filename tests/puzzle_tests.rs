use r_cube::puzzle::{Direction, Puzzle, TILE_COUNT};

#[test]
fn test_puzzle_default() {
    let puzzle = Puzzle::default();
    assert!(puzzle.is_solved());
}

#[test]
fn test_new_puzzle_is_solved() {
    // 新規パズルは解決済み状態
    let puzzle = Puzzle::new();
    assert!(puzzle.is_solved());
}

#[test]
fn test_move_piece() {
    // 解決済みボード: 空白は位置15 (3,3)
    //  1  2  3  4
    //  5  6  7  8
    //  9 10 11 12
    // 13 14 15  0
    let mut puzzle = Puzzle::new();

    // 方向はタイルの移動方向を表す
    // Direction::Right = 空白の左のタイルが右に移動 → 空白は左に移動
    // Direction::Down = 空白の上のタイルが下に移動 → 空白は上に移動

    // (3,3)では空白は右と下に移動できない
    assert!(!puzzle.can_move(Direction::Left));
    assert!(!puzzle.can_move(Direction::Up));

    // 有効な移動
    assert!(puzzle.can_move(Direction::Right));
    assert!(puzzle.can_move(Direction::Down));

    // 移動を実行
    assert!(puzzle.move_piece(Direction::Right));
    // 空白は位置14 (3,2)に移動。タイル15は位置15 (3,3)に移動。
    assert_eq!(puzzle.blank_pos, 14);
    assert_eq!(puzzle.board[15], 15);
    assert!(!puzzle.is_solved());

    // 元に戻す
    assert!(puzzle.move_piece(Direction::Left));
    assert!(puzzle.is_solved());
}

#[test]
fn test_solvability() {
    // 解決済み状態は解決可能
    let p1 = Puzzle::new();
    assert!(p1.is_solvable());

    // 最後の2つのタイルを入れ替え → 解決不可能
    let mut p2 = Puzzle::new();
    p2.board.swap(13, 14);
    assert!(!p2.is_solvable());
}

#[test]
fn test_create_random() {
    // ランダムパズルが有効かどうかを検証
    let puzzle = Puzzle::create_random();
    assert!(puzzle.is_solvable());
    assert_eq!(puzzle.board.len(), TILE_COUNT);
    // 0..15のすべての数値が含まれていることを確認
    let mut counts = [0; TILE_COUNT];
    for &val in &puzzle.board {
        counts[val as usize] += 1;
    }
    for count in counts {
        assert_eq!(count, 1);
    }
}

#[test]
fn test_direction_opposite() {
    assert_eq!(Direction::Up.opposite(), Direction::Down);
    assert_eq!(Direction::Down.opposite(), Direction::Up);
    assert_eq!(Direction::Left.opposite(), Direction::Right);
    assert_eq!(Direction::Right.opposite(), Direction::Left);
}

#[test]
fn test_fmt_display() {
    let puzzle = Puzzle::new();
    let s = format!("{}", puzzle);
    assert!(!s.is_empty());
    assert!(s.contains(" 1  2  3  4"));
}

#[test]
fn test_invalid_move_piece() {
    let mut puzzle = Puzzle::new();
    // 空白は位置15 (3,3)
    // 無効な移動はfalseを返す
    assert!(!puzzle.move_piece(Direction::Left));
    assert!(!puzzle.move_piece(Direction::Up));
}

#[test]
fn test_solvability_branches() {
    // blank_row_from_bottom % 2 == 0 のケースをカバー
    // 空白がインデックス0 (0,0) にある場合、row=0、blank_row_from_bottom = 4（偶数）
    // この場合、inversions % 2 != 0 が真である必要がある

    let mut board = [0u8; TILE_COUNT];
    for (i, cell) in board.iter_mut().enumerate() {
        *cell = i as u8;
    }
    // ボード: 0 1 2 3 ... 15
    // 転倒数 = 0（0を除くとソート済み）
    // 条件: 偶数行では inversions % 2 != 0 が必要
    // 0 % 2 != 0 はfalse → 解決不可能
    let p_even_row_unsolvable = Puzzle {
        board,
        blank_pos: 0,
    };
    assert!(!p_even_row_unsolvable.is_solvable());

    // 転倒数を1つ追加して解決可能にする（1と2を入れ替え）
    let mut board2 = board;
    board2.swap(1, 2);
    let p_even_row_solvable = Puzzle {
        board: board2,
        blank_pos: 0,
    };
    assert!(p_even_row_solvable.is_solvable());
}

#[test]
fn test_is_solved_false() {
    let mut puzzle = Puzzle::new();
    puzzle.board[0] = 2;
    puzzle.board[1] = 1;
    assert!(!puzzle.is_solved());
}

#[test]
fn test_heuristic_values() {
    let mut puzzle = Puzzle::new();
    // 解決済み状態では 0
    assert_eq!(puzzle.heuristic(), 0);

    // 1手動かす
    let _ = puzzle.move_piece(Direction::Right);
    // 各ヒューリスティック値をチェック
    assert!(puzzle.manhattan_distance() > 0);
    assert_eq!(puzzle.linear_conflict(), 0); // 1手では競合は発生しないはず
}

#[test]
fn test_linear_conflict_explicit() {
    let mut puzzle = Puzzle::new();
    // 1行目で 1 と 2 を入れ替え
    // 1 2 3 4 -> 2 1 3 4
    puzzle.board[0] = 2;
    puzzle.board[1] = 1;

    // 解決済み状態からの MD は (0-1).abs + (1-0).abs = 2
    // 線形競合は 2
    // 3 と 4 は正しい位置
    assert!(puzzle.linear_conflict() >= 2);
}
