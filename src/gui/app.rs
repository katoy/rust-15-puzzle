use eframe::egui::{self, FontId, RichText};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::thread;
use std::time::{Duration, Instant};

use super::animation::TileAnimation;
use super::constants::*;
use super::snapshot::Snapshot;
use crate::puzzle::{Direction, Puzzle, SIZE};
use crate::solver::Solver;

/// GUIアプリケーションの状態
pub struct PuzzleApp {
    pub puzzle: Puzzle,
    pub solution: Option<Vec<Direction>>,
    pub solution_step: usize,
    pub status_msg: String,
    pub move_count: usize,

    // ソルバー用の非同期通信
    pub solver_rx: Option<Receiver<Option<Vec<Direction>>>>,
    pub is_solving: bool,

    // アニメーション状態
    pub animations: Vec<TileAnimation>,
    pub pending_moves: Vec<Direction>,

    // スクリーンショット
    pub screenshot_requested: bool,
    pub screenshot_count: usize,
}

impl Default for PuzzleApp {
    fn default() -> Self {
        Self::new()
    }
}

impl PuzzleApp {
    /// 新規アプリケーションを作成
    pub fn new() -> Self {
        Self {
            puzzle: Puzzle::create_random(),
            solution: None,
            solution_step: 0,
            status_msg: "Click tiles to move!".to_owned(),
            move_count: 0,
            solver_rx: None,
            is_solving: false,
            animations: Vec::new(),
            pending_moves: Vec::new(),
            screenshot_requested: false,
            screenshot_count: 0,
        }
    }

    /// ソルバーを別スレッドで起動
    pub fn spawn_solver(&mut self) {
        let puzzle_clone = self.puzzle.clone();
        #[allow(clippy::type_complexity)]
        let (tx, rx): (
            Sender<Option<Vec<Direction>>>,
            Receiver<Option<Vec<Direction>>>,
        ) = channel();

        self.is_solving = true;
        self.status_msg = "Searching for solution...".to_owned();
        self.solver_rx = Some(rx);

        thread::spawn(move || {
            let mut solver = Solver::new(puzzle_clone);
            let result = solver.solve().ok();
            let _ = tx.send(result);
        });
    }

    /// ソルバーの結果を確認
    pub fn check_solver_result(&mut self) {
        if let Some(rx) = &self.solver_rx {
            if let Ok(result) = rx.try_recv() {
                self.is_solving = false;
                self.solver_rx = None;

                match result {
                    Some(path) => {
                        let steps = path.len();
                        self.solution = Some(path);
                        self.solution_step = 0;
                        self.status_msg = format!("Solution found! {} moves", steps);
                    }
                    None => {
                        self.status_msg = "Timeout! Puzzle too complex".to_owned();
                    }
                }
            }
        }
    }

    /// ゲームをリセット
    pub fn reset_game(&mut self) {
        self.puzzle = Puzzle::create_random();
        self.solution = None;
        self.solution_step = 0;
        self.move_count = 0;
        self.status_msg = "New game started!".to_owned();
        self.animations.clear();
        self.pending_moves.clear();
    }

    /// アニメーション中かどうかを判定
    pub fn is_animating(&self) -> bool {
        !self.animations.is_empty() || !self.pending_moves.is_empty()
    }

    /// アニメーション付きで移動を実行
    pub fn execute_move_with_animation(&mut self, dir: Direction) {
        let blank_pos = self.puzzle.blank_pos;
        let target_pos = match dir {
            Direction::Up => blank_pos + SIZE,
            Direction::Down => blank_pos.wrapping_sub(SIZE),
            Direction::Left => blank_pos + 1,
            Direction::Right => blank_pos.wrapping_sub(1),
        };

        if target_pos < SIZE * SIZE {
            let tile_value = self.puzzle.board[target_pos];
            if tile_value != 0 {
                // アニメーションを開始
                self.animations.push(TileAnimation {
                    tile_value,
                    from_idx: target_pos,
                    to_idx: blank_pos,
                    start_time: Instant::now(),
                    duration: Duration::from_millis(ANIMATION_DURATION_MS),
                });
            }
        }

        // 実際のパズル状態を更新
        self.puzzle.move_piece(dir);
        self.move_count += 1;
    }

    /// 複数タイル移動をアニメーション付きでキュー
    pub fn queue_moves_with_animation(&mut self, moves: Vec<Direction>) {
        if moves.is_empty() {
            return;
        }

        // 最初の移動を開始
        let first_move = moves[0];
        self.execute_move_with_animation(first_move);

        // 残りをpending_movesに追加
        for m in moves.into_iter().skip(1) {
            self.pending_moves.push(m);
        }
    }

    /// アニメーションの更新と完了チェック
    pub fn update_animations(&mut self) {
        let now = Instant::now();

        // 完了したアニメーションを削除
        self.animations
            .retain(|anim| now.duration_since(anim.start_time) < anim.duration);

        // アニメーションが完了してpendingがあれば次の移動を開始
        if self.animations.is_empty() && !self.pending_moves.is_empty() {
            let next_move = self.pending_moves.remove(0);
            self.execute_move_with_animation(next_move);
        }

        // 全て完了したらステータス更新
        if !self.is_animating() && self.puzzle.is_solved() && self.move_count > 0 {
            self.status_msg = "Puzzle Complete!".to_owned();
        }
    }
}

impl eframe::App for PuzzleApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.check_solver_result();

        // アニメーション更新
        self.update_animations();

        // キーボード入力を処理（アニメーション中は入力を無視）
        if !self.is_animating() {
            self.handle_keyboard(ctx);
        }

        // スクリーンショット処理
        if self.screenshot_requested {
            ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(egui::UserData::default()));
            self.screenshot_requested = false;
        }

        // スクリーンショットの結果を処理
        ctx.input(|i| {
            for event in &i.raw.events {
                if let egui::Event::Screenshot { image, .. } = event {
                    self.screenshot_count += 1;
                    let filename =
                        format!("screens/puzzle_screenshot_{}.png", self.screenshot_count);

                    if let Err(e) = Snapshot::save(image, &filename) {
                        self.status_msg = e;
                    } else {
                        self.status_msg = format!("Saved: {}", filename);
                    }
                }
            }
        });

        egui::CentralPanel::default()
            .frame(egui::Frame::none().fill(BG_DARK))
            .show(ctx, |ui| {
                ui.vertical_centered(|ui| {
                    ui.add_space(20.0);

                    // タイトル
                    ui.label(
                        RichText::new("15 PUZZLE")
                            .font(FontId::proportional(36.0))
                            .color(TEXT_PRIMARY),
                    );

                    ui.add_space(5.0);
                    ui.label(
                        RichText::new("Built with Rust + egui")
                            .font(FontId::proportional(14.0))
                            .color(TEXT_SECONDARY),
                    );

                    ui.add_space(20.0);

                    // 統計バー
                    ui.horizontal(|ui| {
                        ui.add_space(40.0);

                        // 手数カウンター
                        ui.group(|ui| {
                            ui.set_min_width(100.0);
                            ui.vertical_centered(|ui| {
                                ui.label(
                                    RichText::new(format!("{}", self.move_count))
                                        .font(FontId::proportional(24.0))
                                        .color(ACCENT_LIGHT),
                                );
                                ui.label(
                                    RichText::new("Moves")
                                        .font(FontId::proportional(12.0))
                                        .color(TEXT_SECONDARY),
                                );
                            });
                        });

                        ui.add_space(20.0);

                        // 解答進捗（常に表示）
                        ui.group(|ui| {
                            ui.set_min_width(100.0);
                            ui.vertical_centered(|ui| {
                                let progress_text = if let Some(sol) = &self.solution {
                                    format!("{} / {}", self.solution_step, sol.len())
                                } else {
                                    "- / -".to_string()
                                };
                                ui.label(
                                    RichText::new(progress_text)
                                        .font(FontId::proportional(24.0))
                                        .color(SUCCESS),
                                );
                                ui.label(
                                    RichText::new("Progress")
                                        .font(FontId::proportional(12.0))
                                        .color(TEXT_SECONDARY),
                                );
                            });
                        });
                    });

                    ui.add_space(15.0);

                    // ステータスメッセージ
                    let status_color = if self.puzzle.is_solved() {
                        SUCCESS
                    } else {
                        WARNING
                    };
                    ui.label(
                        RichText::new(&self.status_msg)
                            .font(FontId::proportional(16.0))
                            .color(status_color),
                    );

                    if self.is_solving {
                        ui.add_space(5.0);
                        ui.spinner();
                    }

                    ui.add_space(5.0);
                    ui.label(
                        RichText::new("Keys: S=Solve, R=New, N=Next, Q=Quit, Arrows=Move")
                            .font(FontId::proportional(11.0))
                            .color(TEXT_SECONDARY),
                    );

                    ui.add_space(10.0);

                    // パズルボード
                    self.render_board(ui);

                    ui.add_space(25.0);

                    // コントロールボタン
                    self.render_controls(ui);

                    // 勝利メッセージ
                    if self.puzzle.is_solved() && self.move_count > 0 && !self.is_animating() {
                        ui.add_space(20.0);
                        ui.label(
                            RichText::new("* * * CONGRATULATIONS! * * *")
                                .font(FontId::proportional(20.0))
                                .color(SUCCESS),
                        );
                    }
                });
            });

        // ソルバー実行中またはアニメーション中は継続的に再描画
        if self.is_solving || self.is_animating() {
            ctx.request_repaint();
        }
    }
}

impl PuzzleApp {
    /// キーボード入力を処理
    pub fn handle_keyboard(&mut self, ctx: &egui::Context) {
        use egui::Key;

        ctx.input(|i| {
            // Q = 終了
            if i.key_pressed(Key::Q) {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
            // S = 解答
            if i.key_pressed(Key::S) && !self.is_solving && !self.puzzle.is_solved() {
                self.spawn_solver();
            }
            // R = リセット/新規ゲーム
            if i.key_pressed(Key::R) && !self.is_solving {
                self.reset_game();
            }
            // N = 次のステップ（アニメーション付き）
            if i.key_pressed(Key::N) {
                if let Some(sol) = &self.solution.clone() {
                    if self.solution_step < sol.len() {
                        let dir = sol[self.solution_step];
                        self.solution_step += 1;
                        self.execute_move_with_animation(dir);
                        if self.solution_step >= sol.len() {
                            self.status_msg = "Puzzle Complete!".to_owned();
                        } else {
                            self.status_msg =
                                format!("{} moves left", sol.len() - self.solution_step);
                        }
                    }
                }
            }
            // 矢印キーで移動（アニメーション付き）
            if !self.is_solving && self.solution.is_none() {
                if i.key_pressed(Key::ArrowUp) {
                    self.execute_move_with_animation(Direction::Up);
                    self.update_status_after_move();
                }
                if i.key_pressed(Key::ArrowDown) {
                    self.execute_move_with_animation(Direction::Down);
                    self.update_status_after_move();
                }
                if i.key_pressed(Key::ArrowLeft) {
                    self.execute_move_with_animation(Direction::Left);
                    self.update_status_after_move();
                }
                if i.key_pressed(Key::ArrowRight) {
                    self.execute_move_with_animation(Direction::Right);
                    self.update_status_after_move();
                }
            }
        });
    }

    /// 移動後のステータス更新
    pub fn update_status_after_move(&mut self) {
        if self.puzzle.is_solved() {
            self.status_msg = "Puzzle Complete!".to_owned();
        } else {
            self.status_msg = format!("Move #{}", self.move_count);
        }
    }
}
