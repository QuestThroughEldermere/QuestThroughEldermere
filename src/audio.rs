//! Game audio: WAV bank, 10-track playlist rotation, SFX, persisted settings.

use macroquad::audio::{
    load_sound, play_sound, set_sound_volume, stop_sound, PlaySoundParams, Sound,
};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

/// Overworld / play playlist (late-80s 8-bit style).
pub const PLAYLIST: &[&str] = &[
    "music_01_glade.wav",
    "music_02_ruins.wav",
    "music_03_marsh.wav",
    "music_04_peaks.wav",
    "music_05_nightwatch.wav",
    "music_06_road.wav",
    "music_07_cavern.wav",
    "music_08_storm.wav",
    "music_09_dawn.wav",
    "music_10_embers.wav",
];

pub const MENU_TRACK: &str = "music_menu.wav";

/// Seconds between automatic playlist rotations (~2–3 min).
pub const MUSIC_ROTATE_SECS: f32 = 150.0;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AudioSettings {
    pub music_enabled: bool,
    pub music_volume: f32,
    pub sfx_volume: f32,
}

impl Default for AudioSettings {
    fn default() -> Self {
        Self {
            music_enabled: true,
            music_volume: 0.55,
            sfx_volume: 0.70,
        }
    }
}

struct Bank {
    hit: Option<Sound>,
    miss: Option<Sound>,
    death: Option<Sound>,
    level: Option<Sound>,
    ui_click: Option<Sound>,
    backpack: Option<Sound>,
    equip: Option<Sound>,
    spell: Option<Sound>,
    aggro: Option<Sound>,
    playlist: Vec<Option<Sound>>,
    music_menu: Option<Sound>,
}

#[derive(Clone, PartialEq, Eq)]
enum Mode {
    None,
    Menu,
    Playlist(usize),
}

struct AudioState {
    settings: AudioSettings,
    bank: Option<Bank>,
    mode: Mode,
}

static STATE: Mutex<AudioState> = Mutex::new(AudioState {
    settings: AudioSettings {
        music_enabled: true,
        music_volume: 0.55,
        sfx_volume: 0.70,
    },
    bank: None,
    mode: Mode::None,
});

fn game_root() -> PathBuf {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(parent) = exe.parent() {
            let candidates = [
                parent.join("assets"),
                parent.join("..").join("..").join("assets"),
                parent.join("..").join("assets"),
            ];
            for c in candidates {
                if c.is_dir() {
                    return c.parent().unwrap_or(parent).to_path_buf();
                }
            }
            return parent.to_path_buf();
        }
    }
    PathBuf::from(".")
}

pub fn settings_path() -> PathBuf {
    game_root().join("settings.json")
}

pub fn load_settings() -> AudioSettings {
    let path = settings_path();
    if let Ok(data) = std::fs::read_to_string(&path) {
        if let Ok(s) = serde_json::from_str::<AudioSettings>(&data) {
            return AudioSettings {
                music_enabled: s.music_enabled,
                music_volume: s.music_volume.clamp(0.0, 1.0),
                sfx_volume: s.sfx_volume.clamp(0.0, 1.0),
            };
        }
    }
    AudioSettings::default()
}

pub fn save_settings() {
    let Ok(st) = STATE.lock() else { return };
    let path = settings_path();
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if let Ok(json) = serde_json::to_string_pretty(&st.settings) {
        let _ = std::fs::write(path, json);
    }
}

fn resolve_audio(name: &str) -> Option<PathBuf> {
    let root = game_root();
    let rel = Path::new("assets").join("audio").join(name);
    for c in [root.join(&rel), PathBuf::from(&rel), PathBuf::from("assets").join("audio").join(name)] {
        if c.is_file() {
            return Some(c);
        }
    }
    None
}

async fn try_load(name: &str) -> Option<Sound> {
    let path = resolve_audio(name)?;
    let s = path.to_string_lossy().replace('\\', "/");
    match load_sound(&s).await {
        Ok(snd) => Some(snd),
        Err(_) => load_sound(&format!("assets/audio/{name}")).await.ok(),
    }
}

pub async fn init() {
    let settings = load_settings();
    let mut playlist = Vec::with_capacity(PLAYLIST.len());
    for name in PLAYLIST {
        playlist.push(try_load(name).await);
    }
    let bank = Bank {
        hit: try_load("hit.wav").await,
        miss: try_load("miss.wav").await,
        death: try_load("death.wav").await,
        level: try_load("level.wav").await,
        ui_click: try_load("ui_click.wav").await,
        backpack: try_load("backpack.wav").await,
        equip: try_load("equip.wav").await,
        spell: try_load("spell.wav").await,
        aggro: try_load("aggro.wav").await,
        playlist,
        music_menu: try_load(MENU_TRACK).await,
    };
    if let Ok(mut st) = STATE.lock() {
        st.settings = settings;
        st.bank = Some(bank);
        st.mode = Mode::None;
    }
    ensure_music("menu");
}

pub fn settings() -> AudioSettings {
    STATE.lock().map(|s| s.settings.clone()).unwrap_or_default()
}
pub fn music_enabled() -> bool { settings().music_enabled }
pub fn music_volume() -> f32 { settings().music_volume }
pub fn sfx_volume() -> f32 { settings().sfx_volume }

fn effective_music_vol(s: &AudioSettings) -> f32 {
    if !s.music_enabled || s.music_volume <= 0.001 { 0.0 } else { s.music_volume }
}

fn stop_all_music(st: &mut AudioState) {
    if let Some(bank) = st.bank.as_ref() {
        if let Some(m) = bank.music_menu.as_ref() { stop_sound(m); }
        for t in &bank.playlist {
            if let Some(m) = t.as_ref() { stop_sound(m); }
        }
    }
    st.mode = Mode::None;
}

fn current_sound(st: &AudioState) -> Option<Sound> {
    let bank = st.bank.as_ref()?;
    match st.mode {
        Mode::None => None,
        Mode::Menu => bank.music_menu.clone().or_else(|| bank.playlist.iter().find_map(|t| t.clone())),
        Mode::Playlist(i) => bank
            .playlist
            .get(i)
            .and_then(|t| t.clone())
            .or_else(|| bank.playlist.iter().find_map(|t| t.clone())),
    }
}

fn start_mode(st: &mut AudioState, mode: Mode) {
    let vol = effective_music_vol(&st.settings);
    if vol <= 0.001 {
        stop_all_music(st);
        return;
    }
    // same track? just refresh volume
    let same = matches!((&st.mode, &mode), (Mode::Menu, Mode::Menu))
        || matches!((&st.mode, &mode), (Mode::Playlist(a), Mode::Playlist(b)) if a == b);
    if same {
        if let Some(snd) = current_sound(st) {
            set_sound_volume(&snd, vol);
        }
        return;
    }
    stop_all_music(st);
    st.mode = mode;
    if let Some(snd) = current_sound(st) {
        play_sound(&snd, PlaySoundParams { looped: true, volume: vol });
    } else {
        st.mode = Mode::None;
    }
}

/// `"menu"` or `"playlist"` / `"overworld"` (alias).
pub fn ensure_music(which: &str) {
    let Ok(mut st) = STATE.lock() else { return };
    if which == "menu" {
        start_mode(&mut st, Mode::Menu);
    } else {
        let idx = match st.mode {
            Mode::Playlist(i) => i,
            _ => fastrand::usize(0..PLAYLIST.len().max(1)),
        };
        start_mode(&mut st, Mode::Playlist(idx % PLAYLIST.len().max(1)));
    }
}

/// Switch to a different playlist track (zone change / timer).
pub fn next_playlist_track() {
    let Ok(mut st) = STATE.lock() else { return };
    let n = PLAYLIST.len().max(1);
    let cur = match st.mode {
        Mode::Playlist(i) => i,
        _ => 0,
    };
    let mut next = fastrand::usize(0..n);
    if n > 1 {
        while next == cur {
            next = fastrand::usize(0..n);
        }
    }
    start_mode(&mut st, Mode::Playlist(next));
}

pub fn refresh_music_volume() {
    let Ok(mut st) = STATE.lock() else { return };
    let vol = effective_music_vol(&st.settings);
    if vol <= 0.001 {
        stop_all_music(&mut st);
        return;
    }
    match st.mode {
        Mode::None => start_mode(&mut st, Mode::Playlist(0)),
        Mode::Menu => start_mode(&mut st, Mode::Menu),
        Mode::Playlist(i) => start_mode(&mut st, Mode::Playlist(i)),
    }
}

pub fn set_music_enabled(on: bool) {
    if let Ok(mut st) = STATE.lock() {
        st.settings.music_enabled = on;
        if on {
            let mode = match st.mode {
                Mode::Menu => Mode::Menu,
                Mode::Playlist(i) => Mode::Playlist(i),
                Mode::None => Mode::Playlist(0),
            };
            start_mode(&mut st, mode);
        } else {
            stop_all_music(&mut st);
        }
    }
    save_settings();
}

pub fn toggle_music() {
    set_music_enabled(!music_enabled());
}

pub fn set_music_volume(v: f32) {
    if let Ok(mut st) = STATE.lock() {
        st.settings.music_volume = v.clamp(0.0, 1.0);
    }
    save_settings();
    refresh_music_volume();
}

pub fn set_sfx_volume(v: f32) {
    if let Ok(mut st) = STATE.lock() {
        st.settings.sfx_volume = v.clamp(0.0, 1.0);
    }
    save_settings();
}

pub fn nudge_music_volume(delta: f32) {
    set_music_volume((music_volume() + delta).clamp(0.0, 1.0));
}
pub fn nudge_sfx_volume(delta: f32) {
    set_sfx_volume((sfx_volume() + delta).clamp(0.0, 1.0));
}

fn play_sfx(pick: impl Fn(&Bank) -> Option<&Sound>) {
    let Ok(st) = STATE.lock() else { return };
    let vol = st.settings.sfx_volume;
    if vol <= 0.001 { return; }
    let Some(bank) = st.bank.as_ref() else { return };
    let Some(snd) = pick(bank) else { return };
    play_sound(snd, PlaySoundParams { looped: false, volume: vol });
}

pub fn sfx_hit() { play_sfx(|b| b.hit.as_ref()); }
pub fn sfx_miss() { play_sfx(|b| b.miss.as_ref()); }
pub fn sfx_death() { play_sfx(|b| b.death.as_ref()); }
pub fn sfx_level() { play_sfx(|b| b.level.as_ref()); }
pub fn sfx_ui() { play_sfx(|b| b.ui_click.as_ref()); }
pub fn sfx_backpack() { play_sfx(|b| b.backpack.as_ref()); }
pub fn sfx_equip() { play_sfx(|b| b.equip.as_ref()); }
pub fn sfx_spell() { play_sfx(|b| b.spell.as_ref()); }
pub fn sfx_aggro() { play_sfx(|b| b.aggro.as_ref()); }

pub fn current_track_name() -> String {
    let Ok(st) = STATE.lock() else { return "-".into() };
    match st.mode {
        Mode::None => "off".into(),
        Mode::Menu => MENU_TRACK.into(),
        Mode::Playlist(i) => PLAYLIST.get(i).copied().unwrap_or("?").into(),
    }
}
