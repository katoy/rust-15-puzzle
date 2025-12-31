//! 15パズルソルバー
//!
//! IDA*（反復深化A*）アルゴリズムを使用してパズルを解く

use crate::puzzle::{Direction, Puzzle};
use std::cmp::min;
use std::time::{Duration, Instant};

/// ソルバーの設定
#[derive(Debug, Clone)]
pub struct SolverConfig {
    /// タイムアウト時間
    pub timeout: Duration,
    /// 最大探索ノード数
    pub max_nodes: usize,
}

impl Default for SolverConfig {
    fn default() -> Self {
        Self {
            timeout: Duration::from_secs(10),
            max_nodes: 5_000_000,
        }
    }
}

/// 探索の最大閾値
///
/// 15パズルの理論上の最大解法手数は80手程度だが、
/// 安全装置として余裕を持った値を設定している。
/// この値を超える閾値が要求された場合、解なしと判定する。
const MAX_SEARCH_THRESHOLD: usize = 1000;

/// ソルバーのエラー
#[derive(Debug, PartialEq, Eq)]
pub enum SolverError {
    /// タイムアウト
    Timeout,
    /// 最大ノード数に達した
    MaxNodesReached,
    /// 解が見つからない
    NoSolution,
}

/// IDA*アルゴリズムによるパズルソルバー
pub struct Solver {
    initial_state: Puzzle,
    start_time: Option<Instant>,
    config: SolverConfig,
    nodes_searched: usize,
}

/// 探索中の内部エラー
pub enum SearchError {
    /// 次のしきい値
    NextThreshold(usize),
    /// 探索中止（タイムアウト等）
    Aborted(SolverError),
}

impl Solver {
    /// デフォルト設定で新しいソルバーを作成
    pub fn new(puzzle: Puzzle) -> Self {
        Self::with_config(puzzle, SolverConfig::default())
    }

    /// 指定した設定で新しいソルバーを作成
    pub fn with_config(puzzle: Puzzle, config: SolverConfig) -> Self {
        Self {
            initial_state: puzzle,
            start_time: None,
            config,
            nodes_searched: 0,
        }
    }

    /// 停止条件（タイムアウトまたはノード数制限）をチェック
    pub fn check_stop(&self) -> Result<(), SolverError> {
        if self.nodes_searched >= self.config.max_nodes {
            return Err(SolverError::MaxNodesReached);
        }
        if let Some(start) = self.start_time {
            if start.elapsed() >= self.config.timeout {
                return Err(SolverError::Timeout);
            }
        }
        Ok(())
    }

    /// パズルを解く
    pub fn solve(&mut self) -> Result<Vec<Direction>, SolverError> {
        self.start_time = Some(Instant::now());
        self.nodes_searched = 0;

        let root = self.initial_state.clone();
        let mut threshold = root.heuristic();

        loop {
            self.check_stop()?;

            let mut path = Vec::new();
            let result = self.search(&root, 0, threshold, &mut path, None);

            match result {
                Ok(found_path) => return Ok(found_path),
                Err(SearchError::Aborted(err)) => return Err(err),
                Err(SearchError::NextThreshold(next_threshold)) => {
                    if next_threshold > MAX_SEARCH_THRESHOLD {
                        return Err(SolverError::NoSolution);
                    }
                    threshold = next_threshold;
                }
            }
        }
    }

    /// 深さ優先探索（再帰）
    /// 戻り値: Ok(解のパス) または Err(SearchError)
    pub fn search(
        &mut self,
        puzzle: &Puzzle,
        g: usize,
        threshold: usize,
        path: &mut Vec<Direction>,
        last_move: Option<Direction>,
    ) -> Result<Vec<Direction>, SearchError> {
        self.nodes_searched += 1;

        if let Err(err) = self.check_stop() {
            return Err(SearchError::Aborted(err));
        }

        let h = puzzle.heuristic();
        let f = g + h;

        if f > threshold {
            return Err(SearchError::NextThreshold(f));
        }
        if h == 0 {
            return Ok(path.clone());
        }

        let mut min_threshold = usize::MAX;

        let moves = [
            Direction::Up,
            Direction::Down,
            Direction::Left,
            Direction::Right,
        ];

        for &dir in &moves {
            if let Some(last) = last_move {
                if dir == last.opposite() {
                    continue;
                }
            }

            if puzzle.can_move(dir) {
                let mut next_puzzle = puzzle.clone();
                next_puzzle.move_piece(dir);

                path.push(dir);
                match self.search(&next_puzzle, g + 1, threshold, path, Some(dir)) {
                    Ok(res) => return Ok(res),
                    Err(SearchError::NextThreshold(next_th)) => {
                        min_threshold = min(min_threshold, next_th);
                    }
                    Err(SearchError::Aborted(err)) => return Err(SearchError::Aborted(err)),
                }
                path.pop();
            }
        }

        Err(SearchError::NextThreshold(min_threshold))
    }
}
