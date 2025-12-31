use eframe::egui::{self, Color32, FontId, Pos2, Rect, RichText, Rounding, Stroke, Vec2};
use std::time::Instant;

use super::animation::TileAnimation;
use super::app::PuzzleApp;
use super::constants::*;
use super::utils::*;
use crate::puzzle::SIZE;

impl PuzzleApp {
    /// パズルボードを描画
    pub fn render_board(&mut self, ui: &mut egui::Ui) {
        let tile_size = Vec2::new(70.0, 70.0);
        let spacing = 6.0;
        let board_size = (tile_size.x + spacing) * SIZE as f32 + spacing;

        // 借用問題を回避するためにボード状態をコピー
        let board: Vec<u8> = self.puzzle.board.to_vec();
        let blank_pos = self.puzzle.blank_pos;
        let is_solving = self.is_solving;
        let is_animating = self.is_animating();
        let animations = self.animations.clone();

        // ボード背景とコンテンツ
        egui::Frame::none()
            .fill(BG_PANEL)
            .rounding(Rounding::same(12.0))
            .inner_margin(spacing)
            .show(ui, |ui| {
                // ボード領域を確保
                let (board_rect, _) = ui.allocate_exact_size(
                    Vec2::splat(board_size - spacing * 2.0),
                    egui::Sense::hover(),
                );
                let board_origin = board_rect.min;

                // 各タイルを描画
                for i in 0..SIZE {
                    for j in 0..SIZE {
                        let idx = i * SIZE + j;
                        let val = board[idx];

                        // グリッド上の基本位置
                        let base_pos = Pos2::new(
                            board_origin.x + j as f32 * (tile_size.x + spacing),
                            board_origin.y + i as f32 * (tile_size.y + spacing),
                        );

                        if val == 0 {
                            // 空白タイル
                            let rect = Rect::from_min_size(base_pos, tile_size);
                            ui.painter()
                                .rect_filled(rect, Rounding::same(8.0), TILE_EMPTY);
                        } else {
                            // アニメーション中のタイルかチェック
                            let anim_offset = self.get_tile_animation_offset(
                                val,
                                &animations,
                                tile_size,
                                spacing,
                            );
                            let tile_pos =
                                Pos2::new(base_pos.x + anim_offset.x, base_pos.y + anim_offset.y);
                            let rect = Rect::from_min_size(tile_pos, tile_size);

                            let is_correct = val == (idx + 1) as u8;
                            // アニメーション中でなく、同じ行/列のタイルは移動可能
                            let can_move = !is_solving
                                && !is_animating
                                && is_in_same_row_or_col(idx, blank_pos);

                            // タイル色を決定
                            let base_color = if is_correct {
                                TILE_CORRECT
                            } else {
                                TILE_NORMAL
                            };

                            // クリック判定用のrectを使用
                            let click_rect = Rect::from_min_size(base_pos, tile_size);
                            let response = ui.interact(
                                click_rect,
                                egui::Id::new(format!("tile_{}", idx)),
                                if can_move {
                                    egui::Sense::click()
                                } else {
                                    egui::Sense::hover()
                                },
                            );

                            // ホバー効果
                            let fill_color = if response.hovered() && can_move {
                                TILE_HOVER
                            } else {
                                base_color
                            };

                            // シャドウ付きタイルを描画
                            let shadow_rect = rect.translate(Vec2::new(2.0, 2.0));
                            ui.painter().rect_filled(
                                shadow_rect,
                                Rounding::same(10.0),
                                Color32::from_rgba_unmultiplied(0, 0, 0, 60),
                            );

                            // メインタイル
                            ui.painter()
                                .rect_filled(rect, Rounding::same(10.0), fill_color);

                            // 正解位置タイルのボーダー
                            if is_correct {
                                ui.painter().rect_stroke(
                                    rect,
                                    Rounding::same(10.0),
                                    Stroke::new(2.0, Color32::from_rgb(100, 220, 140)),
                                );
                            }

                            // タイル番号
                            ui.painter().text(
                                rect.center(),
                                egui::Align2::CENTER_CENTER,
                                format!("{}", val),
                                FontId::proportional(28.0),
                                TEXT_PRIMARY,
                            );

                            // クリック処理（アニメーション付き複数タイル移動）
                            if response.clicked() && can_move {
                                let moves = crate::gui::get_moves_to_blank(idx, blank_pos);
                                // ステータスを更新
                                if self.solution.is_some() {
                                    self.solution = None;
                                }
                                self.status_msg = format!("Moving {} tiles...", moves.len());

                                // アニメーション付きで移動をキュー
                                self.queue_moves_with_animation(moves);
                            }
                        }
                    }
                }
            });
    }

    /// タイルのアニメーションオフセットを取得
    pub fn get_tile_animation_offset(
        &self,
        tile_value: u8,
        animations: &[TileAnimation],
        tile_size: Vec2,
        spacing: f32,
    ) -> Vec2 {
        for anim in animations {
            if anim.tile_value == tile_value {
                let now = Instant::now();
                let elapsed = now.duration_since(anim.start_time);
                let progress = (elapsed.as_secs_f32() / anim.duration.as_secs_f32()).min(1.0);

                // イージング関数（ease-out）
                let eased = 1.0 - (1.0 - progress).powi(3);

                // 元の位置から目標位置への差分
                let from_row = anim.from_idx / SIZE;
                let from_col = anim.from_idx % SIZE;
                let to_row = anim.to_idx / SIZE;
                let to_col = anim.to_idx % SIZE;

                let delta_x = (to_col as f32 - from_col as f32) * (tile_size.x + spacing);
                let delta_y = (to_row as f32 - from_row as f32) * (tile_size.y + spacing);

                // 現在の進行度に基づくオフセット（元位置からの差分として返す）
                // 注意: タイルは既に新しい位置にいるので、逆方向にオフセット
                return Vec2::new(-delta_x * (1.0 - eased), -delta_y * (1.0 - eased));
            }
        }
        Vec2::ZERO
    }

    /// コントロールボタンを描画
    pub fn render_controls(&mut self, ui: &mut egui::Ui) {
        let button_size = Vec2::new(80.0, 36.0);
        let button_spacing = 8.0;

        // 借用問題を回避するためにソリューションをクローン
        let solution_clone = self.solution.clone();
        let is_solving = self.is_solving;
        let is_solved = self.puzzle.is_solved();
        let is_animating = self.is_animating();

        // 1行目: New, Solve, Quit（左揃え）
        ui.horizontal(|ui| {
            // 新規ゲームボタン
            let new_game_btn = egui::Button::new(
                RichText::new("New")
                    .font(FontId::proportional(14.0))
                    .color(TEXT_PRIMARY),
            )
            .min_size(button_size)
            .fill(ACCENT)
            .rounding(Rounding::same(8.0));

            if ui
                .add_enabled(!is_solving && !is_animating, new_game_btn)
                .clicked()
            {
                self.reset_game();
            }

            ui.add_space(button_spacing);

            // 解答ボタン
            let solve_btn = egui::Button::new(
                RichText::new("Solve")
                    .font(FontId::proportional(14.0))
                    .color(TEXT_PRIMARY),
            )
            .min_size(button_size)
            .fill(Color32::from_rgb(60, 120, 180))
            .rounding(Rounding::same(8.0));

            if ui
                .add_enabled(!is_solving && !is_solved && !is_animating, solve_btn)
                .clicked()
            {
                self.spawn_solver();
            }

            ui.add_space(button_spacing);

            // 終了ボタン
            let quit_btn = egui::Button::new(
                RichText::new("Quit")
                    .font(FontId::proportional(14.0))
                    .color(TEXT_PRIMARY),
            )
            .min_size(button_size)
            .fill(Color32::from_rgb(120, 60, 60))
            .rounding(Rounding::same(8.0));

            if ui.add(quit_btn).clicked() {
                ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
            }

            ui.add_space(button_spacing);

            // スクリーンショットボタン
            let screenshot_btn = egui::Button::new(
                RichText::new("📷")
                    .font(FontId::proportional(14.0))
                    .color(TEXT_PRIMARY),
            )
            .min_size(Vec2::new(40.0, 36.0))
            .fill(Color32::from_rgb(80, 80, 100))
            .rounding(Rounding::same(8.0));

            if ui.add(screenshot_btn).clicked() {
                self.screenshot_requested = true;
            }
        });

        // 2行目: Prev, Next（常に表示、solutionがない時はdisabled）
        ui.add_space(button_spacing);

        ui.horizontal(|ui| {
            let has_solution = solution_clone.is_some();
            let sol_len = solution_clone.as_ref().map_or(0, |s| s.len());
            let can_prev = has_solution && self.solution_step > 0;
            let can_next = has_solution && self.solution_step < sol_len;

            // Prevボタン
            let prev_btn = egui::Button::new(
                RichText::new("◀ Prev")
                    .font(FontId::proportional(14.0))
                    .color(TEXT_PRIMARY),
            )
            .min_size(button_size)
            .fill(Color32::from_rgb(100, 100, 140))
            .rounding(Rounding::same(8.0));

            if ui
                .add_enabled(can_prev && !is_animating, prev_btn)
                .clicked()
            {
                if let Some(sol) = &solution_clone {
                    // 1ステップ戻る
                    self.solution_step -= 1;
                    let dir = sol[self.solution_step];
                    self.puzzle.move_piece(dir.opposite());
                    self.move_count = self.move_count.saturating_sub(1);
                    self.status_msg = format!("{} moves left", sol.len() - self.solution_step);
                }
            }

            ui.add_space(button_spacing);

            // Nextボタン
            let next_btn = egui::Button::new(
                RichText::new("Next ▶")
                    .font(FontId::proportional(14.0))
                    .color(TEXT_PRIMARY),
            )
            .min_size(button_size)
            .fill(SUCCESS)
            .rounding(Rounding::same(8.0));

            if ui
                .add_enabled(can_next && !is_animating, next_btn)
                .clicked()
            {
                if let Some(sol) = &solution_clone {
                    let dir = sol[self.solution_step];
                    self.solution_step += 1;
                    self.execute_move_with_animation(dir);

                    if self.solution_step >= sol.len() {
                        self.status_msg = "Puzzle Complete!".to_owned();
                    } else {
                        self.status_msg = format!("{} moves left", sol.len() - self.solution_step);
                    }
                }
            }
        });
    }
}
