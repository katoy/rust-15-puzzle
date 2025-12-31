use r_cube::puzzle::{Direction, Puzzle};
use r_cube::solver::{Solver, SolverConfig, SolverError};
use std::time::Duration;

#[test]
fn test_solver_check_stop_no_start() {
    let puzzle = Puzzle::new();
    let solver = Solver::new(puzzle);
    // solve() を呼ぶ前（start_time が None）でも Ok(()) を返すことを確認
    assert!(solver.check_stop().is_ok());
}

#[test]
fn test_solver_no_solution_explicit() {
    // 最大閾値を超える探索が必要なパズルを作成
    // 非常に短いタイムアウトと小さいノード制限で、NoSolution を誘発
    let puzzle = Puzzle::create_random();

    let config = SolverConfig {
        timeout: Duration::from_millis(1), // 極端に短いタイムアウト
        max_nodes: 10,                     // 極端に少ないノード数
    };

    let mut solver = Solver::with_config(puzzle, config);
    let result = solver.solve();

    // タイムアウトまたは最大ノード到達のいずれかのエラーになるはず
    assert!(matches!(
        result,
        Err(SolverError::Timeout) | Err(SolverError::MaxNodesReached)
    ));
}

#[test]
fn test_solver_max_threshold_exceeded() {
    // 解決不可能なパズルを作成（タイル2つを入れ替え）
    let mut puzzle = Puzzle::new();
    // 1と2を入れ替えて解決不可能にする
    puzzle.board[0] = 2;
    puzzle.board[1] = 1;

    let mut solver = Solver::new(puzzle);
    let result = solver.solve();

    // 解決不可能なパズルなので、最終的に NoSolution になるはず
    // （ただし、タイムアウトやノード制限に先に到達する可能性もある）
    assert!(matches!(
        result,
        Err(SolverError::NoSolution)
            | Err(SolverError::Timeout)
            | Err(SolverError::MaxNodesReached)
    ));
}

#[test]
fn test_solver_trivial() {
    // 解決済みパズルは0手で解ける
    let puzzle = Puzzle::new();
    let mut solver = Solver::new(puzzle);
    let solution = solver.solve();
    assert!(solution.is_ok());
    assert_eq!(solution.unwrap().len(), 0);
}

#[test]
fn test_solver_simple_move() {
    // 1手で解けるパズル
    let mut puzzle = Puzzle::new();
    let _ = puzzle.move_piece(Direction::Right); // 1手動かす

    let mut solver = Solver::new(puzzle);
    let solution = solver.solve();

    assert!(solution.is_ok());
    let path = solution.unwrap();
    assert_eq!(path.len(), 1);
    assert_eq!(path[0], Direction::Left); // 元に戻す移動
}

#[test]
fn test_solver_random_solvable() {
    // ランダムに10手シャッフルしたパズルを解く
    let mut puzzle = Puzzle::new();
    let mut rng = rand::thread_rng();

    for _ in 0..10 {
        let moves = [
            Direction::Up,
            Direction::Down,
            Direction::Left,
            Direction::Right,
        ];
        let mut valid_moves = Vec::new();
        for &d in &moves {
            if puzzle.can_move(d) {
                valid_moves.push(d);
            }
        }
        use rand::seq::SliceRandom;
        let dir = valid_moves.choose(&mut rng).unwrap();
        let _ = puzzle.move_piece(*dir);
    }

    let mut solver = Solver::new(puzzle.clone());
    let solution = solver.solve();
    assert!(solution.is_ok());

    // 解答が正しいか検証
    let mut p_check = puzzle;
    for dir in solution.unwrap() {
        p_check.move_piece(dir);
    }
    assert!(p_check.is_solved());
}

#[test]
fn test_linear_conflict() {
    // 線形競合のあるパズルでヒューリスティックをテスト
    // 行0: 2 1 3 4（1と2が入れ替わっている）
    let mut puzzle = Puzzle::new();
    puzzle.board.swap(0, 1); // 1と2を入れ替え

    // 解決可能にするため、もう一組入れ替える
    puzzle.board.swap(2, 3); // 3と4も入れ替え

    let mut solver = Solver::new(puzzle);
    let _ = solver.solve();
}

#[test]
fn test_linear_conflict_column() {
    // 列方向の線形競合をテスト
    // 列0: 5, 1, ...（1と5が入れ替わっている）
    let mut puzzle = Puzzle::new();
    puzzle.board.swap(0, 4); // 1と5を入れ替え

    // 解決可能にするため、もう一組入れ替える
    puzzle.board.swap(1, 5); // 2と6も入れ替え

    let mut solver = Solver::new(puzzle);
    let _ = solver.solve();
}

#[test]
fn test_solver_timeout() {
    let mut puzzle = Puzzle::new();
    let _ = puzzle.move_piece(Direction::Right);

    let config = SolverConfig {
        timeout: Duration::ZERO, // 即時タイムアウト
        max_nodes: 1000000,
    };
    let mut solver = Solver::with_config(puzzle, config);
    let result = solver.solve();
    assert_eq!(result, Err(SolverError::Timeout));
}

#[test]
fn test_solver_max_nodes() {
    let mut puzzle = Puzzle::new();
    let _ = puzzle.move_piece(Direction::Right);
    let _ = puzzle.move_piece(Direction::Down);

    let config = SolverConfig {
        timeout: Duration::from_secs(10),
        max_nodes: 1, // 極端に小さく設定
    };
    let mut solver = Solver::with_config(puzzle, config);
    let result = solver.solve();
    assert_eq!(result, Err(SolverError::MaxNodesReached));
}

#[test]
fn test_solver_no_solution() {
    let mut board = [0u8; 16];
    for (i, cell) in board.iter_mut().enumerate().take(15) {
        *cell = (i + 1) as u8;
    }
    board[15] = 0;
    // 解決不可能にする (14と15を入れ替え)
    board.swap(13, 14);

    let puzzle = Puzzle {
        board,
        blank_pos: 15,
    };

    let config = SolverConfig {
        timeout: Duration::from_secs(1),
        max_nodes: 1000,
    };
    let mut solver = Solver::with_config(puzzle, config);
    let result = solver.solve();
    // 1000ノードでは探索しきれないので MaxNodesReached または Timeout になる
    assert!(matches!(
        result,
        Err(SolverError::MaxNodesReached) | Err(SolverError::Timeout)
    ));
}
