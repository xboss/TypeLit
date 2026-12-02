#![cfg_attr(
    all(target_os = "windows", not(debug_assertions)),
    windows_subsystem = "windows"
)]

mod confetti;
mod db;
mod index_scene;
mod replay_scene;
mod result_scene;
mod settings_scene;
mod state;
mod typing;
mod typing_scene;
mod typing_widget;
mod ui;

use macroquad::miniquad;
use macroquad::prelude::*;
use std::{time::Duration, time::Instant};

use crate::{
    index_scene::IndexScene, replay_scene::ReplayScene, result_scene::ResultScene,
    settings_scene::SettingsScene, state::*, typing::*, typing_scene::TypingScene,
};

const TARGET_FPS: f64 = 60.0;

enum Scene {
    Index,
    Typing,
    Result,
    Settings,
    Replay,
}

fn window_conf() -> miniquad::conf::Conf {
    miniquad::conf::Conf {
        window_title: "TypeLit".to_string(),
        window_width: 1280,
        window_height: 720,
        // fullscreen: true,
        platform: miniquad::conf::Platform {
            swap_interval: Some(0),
            ..Default::default()
        },
        high_dpi: true,
        sample_count: 8,
        icon: None,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let frame_duration = Duration::from_secs_f64(1.0 / TARGET_FPS);
    let mut next_frame_time = Instant::now();

    let mut state = State::new().await;

    let mut index_scene = IndexScene::new();
    let mut typing_scene = TypingScene::new();
    let mut result_scene = ResultScene::new();
    let mut settings_scene = SettingsScene::new();
    let mut replay_scene: Option<ReplayScene> = None;
    let mut scene = Scene::Index;

    let mut is_running = true;
    while is_running {
        let dt = get_frame_time();

        let action = match scene {
            Scene::Index => {
                index_scene.update(dt, &state);
                index_scene.draw(&state);
                index_scene.handle_input(&state)
            }
            Scene::Typing => {
                typing_scene.update(dt, &state);
                typing_scene.draw(&state);
                typing_scene.handle_input(&state)
            }
            Scene::Result => {
                result_scene.update(dt, &state);
                result_scene.draw(&state);
                result_scene.handle_input(&state)
            }
            Scene::Settings => {
                settings_scene.update(dt, &state);
                settings_scene.draw(&state);
                let act = settings_scene.handle_input(&mut state);
                if act.is_some() {
                    if let Ok(json) = serde_json::to_string(&state.settings) {
                        state.db.update_settings(json);
                    }
                }
                act
            }
            Scene::Replay => {
                let act = if let Some(replay) = &mut replay_scene {
                    replay.update(dt, &state);
                    replay.draw(&state);
                    replay.handle_input(&state)
                } else {
                    None
                };
                act
            }
        };

        match action {
            Some(Action::Exit) => is_running = false,
            Some(Action::Index) => {
                scene = Scene::Index;
            }
            Some(Action::ShowResult(round_info)) => {
                scene = Scene::Result;
                result_scene.reset();
                result_scene.set_round_info(round_info, &state);
            }
            Some(Action::StartTyping) => {
                typing_scene.reset();
                let (words, word_attr_map) = pick_words(&state).await;
                typing_scene.feed_words(words, word_attr_map);
                scene = Scene::Typing;
            }
            Some(Action::RestartTyping) => {
                typing_scene.again();
                scene = Scene::Typing;
            }
            Some(Action::ContinueTyping) => {
                typing_scene.resume();
                scene = Scene::Typing;
            }
            Some(Action::ShowSettings(origin)) => {
                settings_scene.origin = origin;
                scene = Scene::Settings;
            }
            Some(Action::Replay(round_info)) => {
                replay_scene = Some(ReplayScene::new(round_info));
                scene = Scene::Replay;
            }
            None => {}
        }

        // draw_fps();
        if state.settings.is_fps_locking {
            // 限制 60 FPS
            next_frame_time += frame_duration;
            let now = Instant::now();
            if next_frame_time > now {
                std::thread::sleep(next_frame_time - now);
            } else {
                next_frame_time = now;
            }
        }

        next_frame().await;
    }
}
