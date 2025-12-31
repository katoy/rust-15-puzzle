pub mod animation;
pub mod app;
pub mod constants;
pub mod render;
pub mod snapshot;
pub mod utils;

use crate::puzzle::Direction;
use crate::puzzle::SIZE;
pub use app::PuzzleApp;
use constants::*;
use eframe::egui;

/// GUIを実行
pub fn run() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([450.0, 700.0])
            .with_min_inner_size([400.0, 650.0]),
        ..Default::default()
    };
    eframe::run_native(
        "15 Puzzle",
        options,
        Box::new(|cc| {
            // ダークテーマを設定
            let mut visuals = egui::Visuals::dark();
            visuals.panel_fill = BG_DARK;
            visuals.window_fill = BG_PANEL;
            cc.egui_ctx.set_visuals(visuals);
            Ok(Box::new(PuzzleApp::new()))
        }),
    )
}

/// タイルから空白までの移動方向のリストを取得
/// 複数のタイルを一度に移動させる
pub fn get_moves_to_blank(piece_idx: usize, blank_idx: usize) -> Vec<Direction> {
    let r_p = piece_idx / SIZE;
    let c_p = piece_idx % SIZE;
    let r_b = blank_idx / SIZE;
    let c_b = blank_idx % SIZE;

    let mut moves = Vec::new();

    if r_p == r_b {
        // 同じ行
        if c_p < c_b {
            // タイルは空白の左側 → 各タイルを右に移動（空白が左に移動）
            for _ in c_p..c_b {
                moves.push(Direction::Right);
            }
        } else {
            // タイルは空白の右側 → 各タイルを左に移動（空白が右に移動）
            for _ in c_b..c_p {
                moves.push(Direction::Left);
            }
        }
    } else if c_p == c_b {
        // 同じ列
        if r_p < r_b {
            // タイルは空白の上側 → 各タイルを下に移動（空白が上に移動）
            for _ in r_p..r_b {
                moves.push(Direction::Down);
            }
        } else {
            // タイルは空白の下側 → 各タイルを上に移動（空白が下に移動）
            for _ in r_b..r_p {
                moves.push(Direction::Up);
            }
        }
    }

    moves
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_moves_to_blank_same_row() {
        // 空白が右、タイルが左の場合
        // idx=0 (0,0), blank=3 (0,3) → 3手Right
        let moves = get_moves_to_blank(0, 3);
        assert_eq!(moves.len(), 3);
        assert!(moves.iter().all(|&d| d == Direction::Right));

        // 空白が左、タイルが右の場合
        // idx=3 (0,3), blank=0 (0,0) → 3手Left
        let moves = get_moves_to_blank(3, 0);
        assert_eq!(moves.len(), 3);
        assert!(moves.iter().all(|&d| d == Direction::Left));
    }

    #[test]
    fn test_get_moves_to_blank_same_col() {
        // 空白が下、タイルが上の場合
        // idx=0 (0,0), blank=12 (3,0) → 3手Down
        let moves = get_moves_to_blank(0, 12);
        assert_eq!(moves.len(), 3);
        assert!(moves.iter().all(|&d| d == Direction::Down));

        // 空白が上、タイルが下の場合
        // idx=12 (3,0), blank=0 (0,0) → 3手Up
        let moves = get_moves_to_blank(12, 0);
        assert_eq!(moves.len(), 3);
        assert!(moves.iter().all(|&d| d == Direction::Up));
    }

    #[test]
    fn test_get_moves_to_blank_adjacent() {
        // 隣接する場合は1手
        let moves = get_moves_to_blank(0, 1); // (0,0) と (0,1)
        assert_eq!(moves.len(), 1);
        assert_eq!(moves[0], Direction::Right);

        let moves = get_moves_to_blank(4, 0); // (1,0) と (0,0)
        assert_eq!(moves.len(), 1);
        assert_eq!(moves[0], Direction::Up);
    }
}
