mod armour;
mod attrs;
mod audio;
mod character;
mod combat;
mod constants;
mod game;
mod helpdocs;
mod inventory;
mod loot;
mod magic;
mod map;
mod portraits;
mod quests;
mod save;
mod shop;
mod skills;
mod spells;
mod timeofday;
mod weapons;

use constants::{GAME_TITLE, VERSION, WINDOW_H, WINDOW_W};
use game::Game;
use macroquad::prelude::*;

fn window_conf() -> Conf {
    Conf {
        window_title: format!("{} {}", GAME_TITLE, VERSION),
        window_width: WINDOW_W as i32,
        window_height: WINDOW_H as i32,
        fullscreen: false,
        window_resizable: true, // native maximize / minimize / restore
        high_dpi: false,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let _ = save::ensure_saves_dir();
    audio::init().await;

    let args: Vec<String> = std::env::args().collect();
    let mut game = Game::new();

    if let Some(i) = args.iter().position(|a| a == "--demo-screenshot") {
        let path = args
            .get(i + 1)
            .cloned()
            .unwrap_or_else(|| r"media\slice1-demo.png".into());
        let mode = args
            .iter()
            .position(|a| a == "--demo-mode")
            .and_then(|j| args.get(j + 1))
            .map(|s| s.as_str())
            .unwrap_or("play");
        game.enter_demo(mode, Some(path));
    } else if args.iter().any(|a| a == "--demo-play") {
        game.enter_demo("play", None);
    } else if args.iter().any(|a| a == "--demo-fog") {
        game.enter_demo("fog", None);
    } else if args.iter().any(|a| a == "--demo-village") {
        game.enter_demo("village", None);
    }

    loop {
        game.frame().await;
        next_frame().await;
    }
}