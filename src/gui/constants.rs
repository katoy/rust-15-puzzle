use eframe::egui::Color32;

// UI用カラー定数
pub const BG_DARK: Color32 = Color32::from_rgb(18, 18, 24); // 背景（暗）
pub const BG_PANEL: Color32 = Color32::from_rgb(30, 30, 40); // パネル背景
pub const TILE_NORMAL: Color32 = Color32::from_rgb(70, 130, 180); // 通常タイル（青）
pub const TILE_CORRECT: Color32 = Color32::from_rgb(50, 180, 100); // 正解位置タイル（緑）
pub const TILE_HOVER: Color32 = Color32::from_rgb(100, 160, 220); // ホバー時（明青）
pub const TILE_EMPTY: Color32 = Color32::from_rgb(40, 40, 50); // 空白タイル
pub const TEXT_PRIMARY: Color32 = Color32::from_rgb(240, 240, 250); // プライマリテキスト
pub const TEXT_SECONDARY: Color32 = Color32::from_rgb(160, 160, 180); // セカンダリテキスト
pub const ACCENT: Color32 = Color32::from_rgb(130, 80, 220); // アクセント（紫）
pub const ACCENT_LIGHT: Color32 = Color32::from_rgb(160, 120, 240); // アクセント（明）
pub const SUCCESS: Color32 = Color32::from_rgb(80, 200, 120); // 成功（緑）
pub const WARNING: Color32 = Color32::from_rgb(255, 180, 80); // 警告（オレンジ）

// アニメーション設定
pub const ANIMATION_DURATION_MS: u64 = 120; // 1タイル移動のアニメーション時間（ミリ秒）
