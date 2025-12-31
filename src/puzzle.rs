//! 15パズルのパズルロジック
//!
//! パズルの状態、移動、解法可否判定を提供

use rand::prelude::*;
use std::fmt;

/// パズルのサイズ（4x4）
pub const SIZE: usize = 4;
/// タイルの総数
pub const TILE_COUNT: usize = SIZE * SIZE;

/// タイルの移動方向
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl Direction {
    /// 反対方向を取得
    pub fn opposite(&self) -> Self {
        match self {
            Direction::Up => Direction::Down,
            Direction::Down => Direction::Up,
            Direction::Left => Direction::Right,
            Direction::Right => Direction::Left,
        }
    }
}

/// 15パズルの状態を表す構造体
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct Puzzle {
    /// ボードの状態（0が空白タイル）
    pub board: [u8; TILE_COUNT],
    /// 空白タイルの位置
    pub blank_pos: usize,
}

impl Default for Puzzle {
    fn default() -> Self {
        Self::new()
    }
}

impl Puzzle {
    /// 解決済みの新しいパズルを作成
    #[allow(dead_code)] // テストで使用
    pub fn new() -> Self {
        let mut board = [0u8; TILE_COUNT];
        for (i, cell) in board.iter_mut().enumerate().take(TILE_COUNT - 1) {
            *cell = (i + 1) as u8;
        }
        board[TILE_COUNT - 1] = 0; // 0は空白タイルを表す

        Self {
            board,
            blank_pos: TILE_COUNT - 1,
        }
    }

    /// ランダムパズル生成の最大試行回数
    ///
    /// 解決可能なパズルは約50%の確率で生成されるため、
    /// 200回試行すれば統計的にほぼ確実に成功する。
    const MAX_RANDOM_ATTEMPTS: usize = 200;

    /// ランダムな解決可能パズルを生成
    pub fn create_random() -> Self {
        let mut rng = rand::thread_rng();

        (0..Self::MAX_RANDOM_ATTEMPTS)
            .find_map(|_| {
                let mut board = [0u8; TILE_COUNT];
                for (i, cell) in board.iter_mut().enumerate() {
                    *cell = i as u8; // 0..15 (0は空白)
                }
                // シャッフル
                board.shuffle(&mut rng);

                // 空白位置を検索
                let blank_pos = board.iter().position(|&x| x == 0).unwrap();

                let p = Puzzle { board, blank_pos };
                if p.is_solvable() {
                    Some(p)
                } else {
                    None
                }
            })
            .expect("Failed to generate solvable puzzle after 100 attempts")
    }

    /// パズルが解決可能かどうかを判定
    ///
    /// 転倒数と空白の行位置に基づいて判定する。
    /// 4x4グリッドの場合、偶数幅では転倒数の偶奇と
    /// 空白の行（下から数えて）の偶奇が異なる必要がある。
    pub fn is_solvable(&self) -> bool {
        let mut inversions = 0;
        for i in 0..TILE_COUNT {
            if self.board[i] == 0 {
                continue;
            }
            for j in i + 1..TILE_COUNT {
                if self.board[j] == 0 {
                    continue;
                }
                if self.board[i] > self.board[j] {
                    inversions += 1;
                }
            }
        }

        let blank_row_from_bottom = 4 - (self.blank_pos / SIZE);

        #[allow(clippy::manual_is_multiple_of)]
        if blank_row_from_bottom % 2 == 0 {
            inversions % 2 != 0
        } else {
            inversions % 2 == 0
        }
    }

    /// パズルが解決済みかどうかを判定
    pub fn is_solved(&self) -> bool {
        for i in 0..TILE_COUNT - 1 {
            if self.board[i] != (i + 1) as u8 {
                return false;
            }
        }
        self.board[TILE_COUNT - 1] == 0
    }

    /// 指定した方向に移動可能かどうかを判定
    ///
    /// 方向はタイルの移動方向を表す（空白の移動方向ではない）。
    pub fn can_move(&self, dir: Direction) -> bool {
        self.get_target_pos(dir).is_some()
    }

    /// タイルの移動先インデックスを取得
    fn get_target_pos(&self, dir: Direction) -> Option<usize> {
        let (row, col) = (self.blank_pos / SIZE, self.blank_pos % SIZE);
        match dir {
            Direction::Up => (row < SIZE - 1).then(|| self.blank_pos + SIZE),
            Direction::Down => (row > 0).then(|| self.blank_pos - SIZE),
            Direction::Left => (col < SIZE - 1).then(|| self.blank_pos + 1),
            Direction::Right => (col > 0).then(|| self.blank_pos - 1),
        }
    }

    /// タイルを移動
    ///
    /// 方向はタイルの移動方向を表す（空白の移動方向ではない）。
    pub fn move_piece(&mut self, dir: Direction) -> bool {
        if let Some(pos) = self.get_target_pos(dir) {
            self.board.swap(self.blank_pos, pos);
            self.blank_pos = pos;
            true
        } else {
            false
        }
    }

    /// ヒューリスティック関数: マンハッタン距離 + 線形競合
    pub fn heuristic(&self) -> usize {
        self.manhattan_distance() + self.linear_conflict()
    }

    /// マンハッタン距離を計算
    pub fn manhattan_distance(&self) -> usize {
        let mut md = 0;
        for i in 0..TILE_COUNT {
            let val = self.board[i];
            if val == 0 {
                continue;
            }
            let (r, c) = (i / SIZE, i % SIZE);
            let (tr, tc) = ((val as usize - 1) / SIZE, (val as usize - 1) % SIZE);
            md += (r as isize - tr as isize).unsigned_abs()
                + (c as isize - tc as isize).unsigned_abs();
        }
        md
    }

    /// 線形競合を計算
    pub fn linear_conflict(&self) -> usize {
        let mut lc = 0;
        // 行ごとの競合
        for r in 0..SIZE {
            let mut row_tiles = Vec::new();
            for c in 0..SIZE {
                let val = self.board[r * SIZE + c];
                if val != 0 && (val as usize - 1) / SIZE == r {
                    row_tiles.push((val, c));
                }
            }
            for i in 0..row_tiles.len() {
                for j in i + 1..row_tiles.len() {
                    if (row_tiles[i].0 as usize - 1) % SIZE > (row_tiles[j].0 as usize - 1) % SIZE {
                        lc += 2;
                    }
                }
            }
        }
        // 列ごとの競合
        for c in 0..SIZE {
            let mut col_tiles = Vec::new();
            for r in 0..SIZE {
                let val = self.board[r * SIZE + c];
                if val != 0 && (val as usize - 1) % SIZE == c {
                    col_tiles.push((val, r));
                }
            }
            for i in 0..col_tiles.len() {
                for j in i + 1..col_tiles.len() {
                    if (col_tiles[i].0 as usize - 1) / SIZE > (col_tiles[j].0 as usize - 1) / SIZE {
                        lc += 2;
                    }
                }
            }
        }
        lc
    }
}

impl fmt::Display for Puzzle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut s = String::new();
        for row in 0..SIZE {
            for col in 0..SIZE {
                let val = self.board[row * SIZE + col];
                if val == 0 {
                    s.push_str("   ");
                } else {
                    s.push_str(&format!("{:2} ", val));
                }
            }
            s.push('\n');
        }
        write!(f, "{}", s)
    }
}
