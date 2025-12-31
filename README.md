# r-cube: Rust 15 パズル

15パズル（スライドパズル）のRust実装です。GUIとTUI両方のインターフェースを備え、IDA*アルゴリズムによる自動解決機能を搭載しています。

## 目次

- [r-cube: Rust 15 パズル](#r-cube-rust-15-パズル)
  - [目次](#目次)
  - [スクリーンショット](#スクリーンショット)
    - [GUI モード](#gui-モード)
    - [TUI モード](#tui-モード)
  - [機能](#機能)
  - [必要要件](#必要要件)
  - [インストール](#インストール)
  - [使い方](#使い方)
    - [GUIモード](#guiモード)
    - [TUIモード](#tuiモード)
  - [プロジェクト構成](#プロジェクト構成)
  - [アルゴリズム](#アルゴリズム)
    - [IDA\* (Iterative Deepening A\*)](#ida-iterative-deepening-a)
    - [ヒューリスティック関数](#ヒューリスティック関数)
  - [テスト](#テスト)
  - [ライセンス](#ライセンス)

## スクリーンショット

### GUI モード

![GUI Screenshot](images/puzzle_screenshot_1.png)

### TUI モード

![TUI Screenshot](images/puzzle_screenshot_2.png)

## 機能

- 🎮 **GUI / TUI 両対応** - egui/eframeによるモダンなダークテーマGUIとratatuiによるターミナルUI
- 🧩 **ランダムパズル生成** - 常に解ける状態のパズルを生成
- 🤖 **自動解決** - IDA*アルゴリズムで最適解を探索（10秒/500万ノード制限のタイムアウト機能付き）
- 📷 **スクリーンショット** - ゲーム画面を `screens` フォルダに保存
- ⌨️ **キーボード/マウス操作** - 直感的な操作が可能
- 🎨 **ビジュアルフィードバック** - 正しい位置にあるタイルは緑色でハイライト表示
- 🔄 **複数タイル一括移動** - 同じ行/列のタイルをクリックで一度に移動

## 必要要件

- Rust 1.70.0 以上（stable推奨）
- macOS / Linux / Windows

> **注意**: Rust nightlyでは一部のGUI依存関係に互換性問題があるため、stableの使用を推奨します。

## インストール

```bash
git clone https://github.com/katoy/study-rust.git
cd study-rust/r-cube
cargo build --release
```

## 使い方

### GUIモード

```bash
cargo run
# または
cargo run -- --mode gui
```

**マウス操作:**

| 操作             | 説明                                               |
| :--------------- | :------------------------------------------------- |
| タイルをクリック | タイルを移動（同じ行/列なら複数タイル一括移動）    |
| New ボタン       | 新しいゲームを開始                                 |
| Solve ボタン     | 自動で解決（探索中は Spinner が表示されます）      |
| Prev ボタン      | 解決手順を1ステップ戻る（解決後/探索中断後に有効） |
| Next ボタン      | 解決手順を1ステップ進む（解決後/探索中断後に有効） |
| Quit ボタン      | アプリを終了                                       |
| 📷 ボタン         | スクリーンショットを `screens` フォルダに保存      |

**キーボードショートカット:**

| キー | 説明         |
| ---- | ------------ |
| `S`  | 自動で解決   |
| `R`  | 新しいゲーム |
| `N`  | 次のステップ |
| `Q`  | 終了         |
| ↑↓←→ | タイルを移動 |

**GUIの特徴:**

- ダークテーマのモダンなデザイン
- 青色タイル（通常状態）、緑色タイル（正解位置）
- シャドウ効果による立体感とスムーズなアニメーション（イージング効果付き）
- 手数カウンターと解決進捗（Progress）のリアルタイム表示
- 解決前後でレイアウトが崩れない安定したボード配置
- **複数タイル一括移動機能**
- **ワンクリック・スクリーンショット機能**（`screens/` 以下に自動保存）

### TUIモード

```bash
cargo run -- --mode cui
```

| キー | 説明         |
| ---- | ------------ |
| ↑↓←→ | タイルを移動 |
| `s`  | 自動で解決   |
| `n`  | 次のステップ |
| `p`  | 前のステップ |
| `r`  | 新しいゲーム |
| `q`  | 終了         |

## プロジェクト構成

```text
r-cube/
├── Cargo.toml
├── README.md
├── LICENSE
├── src/
│   ├── lib.rs       # ライブラリエントリポイント（各モジュールを公開）
│   ├── main.rs      # エントリーポイント、CLIパーサー
│   ├── puzzle.rs    # パズルのコアロジック
│   ├── solver.rs    # IDA*ソルバー
│   ├── gui/         # GUIモジュール（app, render, snapshot等に分割）
│   └── tui.rs       # TUIモジュール
└── tests/           # 統合テスト（puzzle_tests.rs, solver_tests.rs）
```

## アルゴリズム

### IDA* (Iterative Deepening A*)

深さ制限付きの反復深化探索とA*のヒューリスティックを組み合わせた探索アルゴリズムを使用しています。

### ヒューリスティック関数

1. **マンハッタン距離** - 各タイルの現在位置から目標位置までの距離の合計
2. **線形競合** - 同じ行/列にあるタイルが互いにブロックしている場合のペナルティ

これにより、効率的に最適解を探索できます。

## テスト

テストの実行方法:

```bash
# 全テストを実行
cargo test

# カバレッジの測定 (cargo-llvm-cov が必要)
cargo llvm-cov --ignore-filename-regex "gui|tui|main" --summary-only
cargo llvm-cov --ignore-filename-regex "gui|tui|main" --text
```

コアモジュール（UI以外）については **99%以上** のテストカバレッジを達成しています。

| モジュール      | 行カバレッジ | 関数カバレッジ | ブランチカバレッジ | 備考         |
| :-------------- | :----------- | :------------- | :----------------- | :----------- |
| `src/puzzle.rs` | **99.55%**   | **100.00%**    | **99.31%**         | ほぼ完全網羅 |
| `src/solver.rs` | **99.16%**   | **100.00%**    | **98.91%**         | ほぼ完全網羅 |

> **注**: `solver.rs` の未カバー行は、実用上到達困難な安全装置（最大探索閾値超過時の `NoSolution` 返却）です。

テストコードは `tests/` フォルダに分離されており、ライブラリのパブリック API を通じて検証を行っています。

**tests/puzzle_tests.rs:**

- `test_new_puzzle_is_solved` - 新規パズルが解決済み状態であることを確認
- `test_puzzle_default` - Default トレイトの実装テスト
- `test_move_piece` - タイル移動の動作確認
- `test_solvability` - 解法可否判定のテスト
- `test_solvability_branches` - 解法可否判定の分岐カバレッジ
- `test_create_random` - ランダムパズル生成のテスト
- `test_direction_opposite` - 方向の反転テスト
- `test_invalid_move_piece` - 無効な移動のテスト
- `test_heuristic_values` - 各種ヒューリスティック値の検証
- `test_linear_conflict_explicit` - 線形競合の明示的検証

**tests/solver_tests.rs:**

- `test_solver_trivial` - 解決済みパズルの解答テスト
- `test_solver_simple_move` - 1手で解けるパズルのテスト
- `test_solver_random_solvable` - ランダムシャッフルパズルの解答テスト
- `test_linear_conflict` - 行方向の線形競合ヒューリスティックのテスト
- `test_linear_conflict_column` - 列方向の線形競合ヒューリスティックのテスト
- `test_solver_timeout` - タイムアウト機能の動作確認
- `test_solver_max_nodes` - 最大探索ノード制限の動作確認
- `test_solver_no_solution` - 解決不可能なパズルでの終了動作確認
- `test_solver_no_solution_explicit` - 極端な制限条件でのエラー処理テスト
- `test_solver_check_stop_no_start` - 開始時刻未設定時の停止判定テスト
- `test_solver_max_threshold_exceeded` - 解決不可能なパズルでの最大閾値テスト

## ライセンス

MIT License - 詳細は [LICENSE](LICENSE) を参照してください。
