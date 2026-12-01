use macroquad::{
    audio::{PlaySoundParams, play_sound},
    prelude::*,
};

use crate::{state::*, ui::*};

pub struct IndexScene {
    title: String,
    title_font_size: u16,
    title_index: usize,
    title_timer: f32,

    start_btn: Button,
    settings_btn: Button,
    exit_btn: Button,

    tips: Tips,
}

impl IndexScene {
    pub fn new() -> Self {
        let btn_width = 200.0;
        let btn_height = 50.0;

        let title = String::from("TypeLit");
        let title_font_size = 160;
        Self {
            title_index: 0,
            title_font_size,
            title_timer: 0.0,
            title,

            start_btn: Button::new("开始", Rect::new(0.0, 0.0, btn_width, btn_height)),
            settings_btn: Button::new("设置", Rect::new(0.0, 0.0, btn_width, btn_height)),
            exit_btn: Button::new("退出", Rect::new(0.0, 0.0, btn_width, btn_height)),

            tips: Tips::new(),
        }
    }

    pub fn update(&mut self, dt: f32, state: &State) {
        let center_x = screen_width() / 2.0;
        let center_y = screen_height() / 2.0;

        let btn_space = 20.0;

        let btn_width = self.start_btn.rect.w;
        let btn_height = self.start_btn.rect.h;

        let mut btn_y = center_y - btn_height / 2.0 + 30.0;
        self.start_btn.rect.x = center_x - btn_width / 2.0;
        self.start_btn.rect.y = btn_y;

        btn_y += btn_height + btn_space;
        self.settings_btn.rect.x = center_x - btn_width / 2.0;
        self.settings_btn.rect.y = btn_y;

        btn_y += btn_height + btn_space;
        self.exit_btn.rect.x = center_x - btn_width / 2.0;
        self.exit_btn.rect.y = btn_y;

        let chars_per_second = 5.0;
        let title_len = self.title.chars().count();
        if self.title_index < title_len {
            self.title_timer += dt;
            if self.title_timer >= 1.0 / chars_per_second {
                self.title_index += 1;
                self.title_timer = 0.0;
                if state.settings.is_typing_sound {
                    play_sound(
                        &state.type_sound,
                        PlaySoundParams {
                            looped: false,
                            volume: 1.0,
                        },
                    );
                }
            }
        }

        if self.title_index >= title_len {
            self.tips.update(dt, state);
        }
    }

    pub fn draw(&self, state: &State) {
        clear_background(state.palette.bg_color);

        let style = Style {
            font: Some(&state.cn_font),
            font_size: 20,
            text: state.palette.text_correct,
            background: state.palette.status_bg,
            hover: state.palette.main,
            pressed: state.palette.text_untyped,
            border: BLACK,
            ..Default::default()
        };
        self.start_btn.draw(&style);
        self.settings_btn.draw(&style);
        self.exit_btn.draw(&style);

        let dims = measure_text(&self.title, Some(&state.en_font), self.title_font_size, 1.0);
        let x = screen_width() / 2.0 - dims.width / 2.0;
        let y = screen_height() * 0.4;

        draw_text_ex(
            &self.title,
            x,
            y,
            TextParams {
                font: Some(&state.en_font),
                font_size: self.title_font_size,
                color: state.palette.text_untyped,
                ..Default::default()
            },
        );
        let title_len = self.title.chars().count();
        if self.title_index >= title_len {
            // TODO: typing ending
            self.tips.draw(state);
        }

        let display_text: String = self.title.chars().take(self.title_index).collect();
        draw_text_ex(
            &display_text,
            x,
            y,
            TextParams {
                font: Some(&state.en_font),
                font_size: self.title_font_size,
                color: state.palette.main,
                ..Default::default()
            },
        );
    }

    pub fn handle_input(&mut self, state: &State) -> Option<Action> {
        if is_key_pressed(KeyCode::Enter) {
            clear_input_queue();
            return Some(Action::StartTyping);
        }
        if self.start_btn.handle_input() {
            clear_input_queue();
            return Some(Action::StartTyping);
        }
        if self.settings_btn.handle_input() {
            return Some(Action::ShowSettings(SettingsOrigin::Index));
        }
        if self.exit_btn.handle_input() {
            return Some(Action::Exit);
        }
        None
    }
}

struct Tips {
    texts: Vec<String>,
    rect: Rect,
    font_size: u16,
    index: usize,
    alpha: f32,
    dir: bool,
}

impl Tips {
    pub fn new() -> Self {
        let texts = vec![
            String::from("会拼读有助于提高WPM"),
            String::from("“刷分模式”真的很有用（折磨）"),
            String::from("“重复模式”不允许你的十根手指有自己的想法"),
            String::from("累了就来一把“普通模式”放松一下（不是）"),
        ];
        Self {
            texts,
            rect: Rect::new(0.0, 0.0, 0.0, 0.0),
            font_size: 16,
            index: 0,
            alpha: 0.0,
            dir: true,
        }
    }

    pub fn update(&mut self, dt: f32, state: &State) {
        let mut changed = false;
        if self.dir {
            self.alpha += dt * 0.5;
            if self.alpha >= 1.0 {
                self.dir = false;
            }
        } else {
            self.alpha -= dt * 0.5;
            if self.alpha <= 0.0 {
                self.dir = true;
                changed = true;
            }
        }

        if changed {
            changed = false;
            self.alpha = 0.0;
            self.index += 1;
            if self.index >= self.texts.len() {
                self.index = 0;
            }
        }

        let text = &self.texts[self.index];
        let dims = measure_text(text, Some(&state.cn_font), self.font_size, 1.0);
        self.rect.x = screen_width() * 0.5 - dims.width * 0.5;
        self.rect.y = screen_height() * 0.9;
        self.rect.w = dims.width;
        self.rect.h = dims.height;
    }

    pub fn draw(&self, state: &State) {
        let text = &self.texts[self.index];
        let mut color = state.palette.main;
        color.a = self.alpha;
        draw_text_ex(
            text,
            self.rect.x,
            self.rect.y,
            TextParams {
                font: Some(&state.cn_font),
                font_size: self.font_size,
                color,
                ..Default::default()
            },
        );
    }
}
