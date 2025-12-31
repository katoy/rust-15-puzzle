//! 15パズル - ターミナルUI (TUI)
//!
//! ratatuiとcrosstermを使用したターミナルインターフェース

use anyhow::Result;
use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{
    backend::{Backend, CrosstermBackend},
    layout::{Alignment, Constraint, Direction as LayoutDirection, Layout},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
    Frame, Terminal,
};
use std::{io, time::Duration};

use crate::puzzle::{Direction, Puzzle, SIZE};
use crate::solver::Solver;

/// アプリケーションの状態
enum AppState {
    Playing,                       // プレイ中
    Solved(Vec<Direction>, usize), // 解決済み (解答パス, 現在のステップ)
    NoSolution,                    // 解なし
}

/// TUIアプリケーション
struct App {
    puzzle: Puzzle,
    state: AppState,
    message: String,
}

impl App {
    /// 新規アプリケーションを作成
    fn new() -> Self {
        Self {
            puzzle: Puzzle::create_random(),
            state: AppState::Playing,
            message: "矢印キー: 移動, s: 解答, r: 新規, q: 終了".to_string(),
        }
    }

    /// パズルを解く
    fn solve(&mut self) {
        self.message = "解答を探索中...".to_string();
        let mut solver = Solver::new(self.puzzle.clone());
        match solver.solve() {
            Ok(solution) => {
                self.state = AppState::Solved(solution, 0);
                self.message = "解答発見! n: 次へ, p: 前へ".to_string();
            }
            Err(_) => {
                self.state = AppState::NoSolution;
                self.message = "タイムアウト! パズルが複雑すぎます".to_string();
            }
        }
    }

    /// ゲームをリセット
    fn reset(&mut self) {
        self.puzzle = Puzzle::create_random();
        self.state = AppState::Playing;
        self.message = "新しいゲーム開始".to_string();
    }

    /// キーイベントを処理
    /// 戻り値: true の場合はアプリケーションを終了する
    fn handle_key_event(&mut self, key: event::KeyEvent) -> bool {
        match key.code {
            KeyCode::Char('q') => return true,
            KeyCode::Char('r') => self.reset(),
            KeyCode::Char('s') => {
                if matches!(self.state, AppState::Playing) {
                    self.solve();
                }
            }
            KeyCode::Char('n') => {
                if let AppState::Solved(ref path, ref mut idx) = self.state {
                    if *idx < path.len() {
                        self.puzzle.move_piece(path[*idx]);
                        *idx += 1;
                    }
                }
            }
            KeyCode::Char('p') => {
                if let AppState::Solved(ref path, ref mut idx) = self.state {
                    if *idx > 0 {
                        *idx -= 1;
                        let dir = path[*idx];
                        self.puzzle.move_piece(dir.opposite());
                    }
                }
            }
            KeyCode::Left => {
                if matches!(self.state, AppState::Playing) {
                    self.puzzle.move_piece(Direction::Left);
                }
            }
            KeyCode::Right => {
                if matches!(self.state, AppState::Playing) {
                    self.puzzle.move_piece(Direction::Right);
                }
            }
            KeyCode::Up => {
                if matches!(self.state, AppState::Playing) {
                    self.puzzle.move_piece(Direction::Up);
                }
            }
            KeyCode::Down => {
                if matches!(self.state, AppState::Playing) {
                    self.puzzle.move_piece(Direction::Down);
                }
            }
            _ => {}
        }
        false
    }
}

/// TUIを実行
pub fn run() -> Result<()> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let app = App::new();
    let res = run_app(&mut terminal, app);

    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;

    if let Err(err) = res {
        println!("{:?}", err)
    }

    Ok(())
}

/// メインループ
fn run_app<B: Backend>(terminal: &mut Terminal<B>, mut app: App) -> io::Result<()> {
    loop {
        terminal.draw(|f| ui(f, &app))?;

        if event::poll(Duration::from_millis(200))? {
            if let Event::Key(key) = event::read()? {
                if app.handle_key_event(key) {
                    return Ok(());
                }
            }
        }
    }
}

/// UI描画
fn ui(f: &mut Frame, app: &App) {
    let size = f.size();

    // レイアウト: タイトル、ボード、ステータス
    let chunks = Layout::default()
        .direction(LayoutDirection::Vertical)
        .constraints(
            [
                Constraint::Length(3), // タイトル
                Constraint::Min(0),    // ボード
                Constraint::Length(3), // ステータス
            ]
            .as_ref(),
        )
        .split(size);

    // タイトル
    let title = Paragraph::new("Rust 15 Puzzle")
        .style(
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        )
        .alignment(Alignment::Center)
        .block(Block::default().borders(Borders::ALL));
    f.render_widget(title, chunks[0]);

    // パズルボード
    let board_layout = Layout::default()
        .direction(LayoutDirection::Vertical)
        .constraints(
            [
                Constraint::Percentage(20),    // 上パディング
                Constraint::Length(4 * 3 + 2), // 4行 * 高さ + ボーダー
                Constraint::Percentage(20),    // 下パディング
            ]
            .as_ref(),
        )
        .split(chunks[1]);

    let centered_board = Layout::default()
        .direction(LayoutDirection::Horizontal)
        .constraints(
            [
                Constraint::Percentage(30),
                Constraint::Length(4 * 6 + 2), // 4列 * 幅 + ボーダー
                Constraint::Percentage(30),
            ]
            .as_ref(),
        )
        .split(board_layout[1]);

    let block = Block::default().borders(Borders::ALL).title("Board");
    f.render_widget(block, centered_board[1]);

    // グリッド描画
    for i in 0..SIZE {
        for j in 0..SIZE {
            let val = app.puzzle.board[i * SIZE + j];
            let label = if val == 0 {
                "".to_string()
            } else {
                format!("{}", val)
            };

            // セル位置を計算（幅: 6, 高さ: 3）
            let x = centered_board[1].x + 1 + (j as u16 * 6);
            let y = centered_board[1].y + 1 + (i as u16 * 3);

            // 色: 正解位置は緑、空白はグレー、それ以外は白
            let color = if val == 0 {
                Color::DarkGray
            } else if val == (i * SIZE + j + 1) as u8 {
                Color::Green
            } else {
                Color::White
            };

            let cell = Paragraph::new(label)
                .style(Style::default().fg(color).bg(if val == 0 {
                    Color::Reset
                } else {
                    Color::Blue
                }))
                .alignment(Alignment::Center)
                .block(Block::default().borders(Borders::ALL));

            let area = ratatui::layout::Rect::new(x, y, 6, 3);
            f.render_widget(cell, area);
        }
    }

    // ステータスバー
    let status = Paragraph::new(Line::from(vec![
        Span::raw("Status: "),
        Span::styled(&app.message, Style::default().fg(Color::Yellow)),
    ]))
    .block(Block::default().borders(Borders::ALL));
    f.render_widget(status, chunks[2]);
}
