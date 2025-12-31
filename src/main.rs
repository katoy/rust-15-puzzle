//! 15パズル - メインエントリーポイント
//!
//! CLI引数でGUIモードまたはCUIモードを選択可能

use anyhow::Result;
use clap::{Parser, ValueEnum};

use r_cube::{gui, tui};

#[derive(Parser)]
#[command(author, version, about, long_about = None)]
struct Cli {
    /// 動作モード (gui または cui)
    #[arg(short, long, value_enum, default_value_t = Mode::Gui)]
    mode: Mode,
}

#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, ValueEnum)]
enum Mode {
    Gui,
    Cui,
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.mode {
        Mode::Gui => {
            // gui::run は eframe::Result<()> を返すので anyhow::Result に変換
            gui::run().map_err(|e| anyhow::anyhow!("GUI エラー: {}", e))
        }
        Mode::Cui => tui::run(),
    }
}
