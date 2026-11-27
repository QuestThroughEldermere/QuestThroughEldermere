//! Shared layout and balance constants (pass 3).

/// Logical design resolution (letterboxed into the real window).
/// Sized for 160x90 map @ 10px + HUD chrome.
pub const LOGICAL_W: f32 = 1920.0;
pub const LOGICAL_H: f32 = 1080.0;

/// Default window size (resizable / maximizable).
pub const WINDOW_W: f32 = 1920.0;
pub const WINDOW_H: f32 = 1080.0;

/// Square cells so Euclidean FOV stays circular on screen.
pub const CELL_W: f32 = 10.0;
pub const CELL_H: f32 = 10.0;

/// Pass 3 map: taller/narrower than 201x51 for landscape screens.
/// 160x90 @ 10px => 1600x900 (16:9 map plane).
pub const MAP_COLS: usize = 160;
pub const MAP_ROWS: usize = 90;

pub const MAP_PX_W: f32 = MAP_COLS as f32 * CELL_W; // 1600
pub const MAP_PX_H: f32 = MAP_ROWS as f32 * CELL_H; // 900

/// Map origin inside the logical canvas (left sheet + right bars; no top status strip).
pub const MAP_ORIGIN_X: f32 = (LOGICAL_W - MAP_PX_W) * 0.5; // 160
/// Pass 15: drop top strip — map sits near the top with left/right chrome.
pub const MAP_ORIGIN_Y: f32 = 16.0;
/// Play HUD portrait size (must fit in left gutter without overlapping the map).
pub const PLAY_PORTRAIT: f32 = 128.0;

pub const BASE_MOVE_PX_S: f32 = 90.0;
pub const HUMANOID_W: usize = 1;
pub const HUMANOID_H: usize = 2;

pub const ATTR_CREATE_POINTS: i32 = 40;
pub const ATTR_CREATE_MAX: i32 = 20;
pub const ATTR_FLOOR: i32 = 1;
pub const HUMAN_BONUS: i32 = 1;
pub const SKILL_CREATE_POINTS: i32 = 10;

pub const SAVE_SLOTS: usize = 5;
pub const STACK_MAX: i32 = 99;

pub const ZONE_LEVEL: i32 = 1;
pub const MONSTER_BASE_ATTR_POINTS: i32 = 40;

pub const VERSION: &str = "v1.0";
pub const GAME_TITLE: &str = "Quest Through Eldermere";

/// Bracket bonus: floor((mapLevel-1)/20)+1
pub fn bracket_bonus(map_level: i32) -> i32 {
    ((map_level.max(1) - 1) / 20) + 1
}

pub fn bracket_index(level: i32) -> i32 {
    ((level.max(1) - 1) / 20) + 1
}

/// Backpack capacity / grid for character (or zone) level bracket.
/// Returns (slots, cols, rows).
pub fn backpack_grid(level: i32) -> (usize, usize, usize) {
    match bracket_index(level) {
        1 => (12, 4, 3),   // 1-20
        2 => (20, 5, 4),   // 21-40
        3 => (30, 6, 5),   // 41-60
        4 => (42, 7, 6),   // 61-80
        _ => (60, 10, 6),  // 81-100
    }
}

pub fn gold_bracket_range(map_level: i32) -> (i32, i32) {
    let b = bracket_index(map_level);
    let low = 1 + (b - 1) * 15;
    let high = 20 + (b - 1) * 25;
    (low, high)
}

pub fn is_name_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == ' ' || c == '-'
}