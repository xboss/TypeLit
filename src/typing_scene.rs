use crate::{
    state::*,
    typing::*,
    typing_widget::{InputResult, TypingWidget},
    ui::*,
};
use macroquad::{
    audio::{PlaySoundParams, Sound, play_sound},
    prelude::*,
};
use std::{collections::HashMap, fmt::Write};

pub struct TypingScene {
    widget: TypingWidget,
    round_info: RoundInfo,

    pending_initial_reading: bool,

    back_btn: Button,
    time_label_text: String,
    correct_label_text: String,
    incorrect_label_text: String,
}

impl TypingScene {
    pub fn new() -> Self {
        Self {
            widget: TypingWidget::new(),
            round_info: RoundInfo::new(),
            pending_initial_reading: false,
            back_btn: Button::new("返回", Rect::new(10.0, screen_height() - 34.0, 100.0, 28.0)),
            time_label_text: String::new(),
            correct_label_text: String::new(),
            incorrect_label_text: String::new(),
        }
    }

    pub fn reset(&mut self) {
        self.round_info.reset();
        self.reset_widget();
    }

    pub fn again(&mut self) {
        self.round_info.again();
        self.reset_widget();
    }

    fn reset_widget(&mut self) {
        self.widget.reset(&self.round_info);

        let has_word = !self.widget.current_word().is_empty();
        self.round_info.words_count = if has_word { 1 } else { 0 };
        self.pending_initial_reading = has_word;

        self.time_label_text.clear();
        self.correct_label_text.clear();
        self.incorrect_label_text.clear();
    }

    pub fn update(&mut self, dt: f32, state: &State) {
        self.widget.update(dt, &self.round_info, state);
        self.play_initial_word(state);

        // status bar
        self.time_label_text.clear();
        let _ = write!(
            self.time_label_text,
            "用时：{}",
            self.round_info.elapsed_ms() / 1000
        );
        self.incorrect_label_text.clear();
        let _ = write!(
            self.incorrect_label_text,
            "错误：{}",
            self.round_info.incorrect_count
        );
        self.correct_label_text.clear();
        let _ = write!(
            self.correct_label_text,
            "正确：{}",
            self.round_info.correct_count
        );
        self.back_btn.rect = Rect::new(10.0, screen_height() - 34.0, 100.0, 28.0);
    }

    fn play_initial_word(&mut self, state: &State) {
        if self.pending_initial_reading
            && !self.round_info.is_paused()
            && !self.round_info.is_finished()
        {
            self.pending_initial_reading = false;
            self.speak_word(state);
        }
    }

    fn speak_word(&self, state: &State) {
        if !state.settings.is_reading {
            return;
        }

        let sound = self
            .round_info
            .word_attr_map
            .get(self.widget.current_word())
            .and_then(|attr| attr.us_sound.as_ref());

        if let Some(sound) = sound {
            play_sound(
                sound,
                PlaySoundParams {
                    looped: false,
                    volume: 1.8,
                },
            );
        }
    }

    pub fn draw(&self, state: &State) {
        clear_background(state.palette.bg_color);

        let center_x = screen_width() / 2.0;
        let center_y = screen_height() / 2.0;

        self.widget.draw(&self.round_info, state);
        self.draw_status_bar(state);

        if self.round_info.is_paused() {
            // draw mask
            let mut color = state.palette.bg_color;
            color.a = 0.9;
            draw_rectangle(0.0, 0.0, screen_width(), screen_height() - 40.0, color);
            let font_size = 40;
            let text = "暂停...";
            let dims = measure_text(&text, Some(&state.cn_font), font_size, 1.0);
            draw_text_ex(
                &text,
                center_x - dims.width / 2.0,
                center_y - dims.height / 2.0,
                TextParams {
                    font: Some(&state.cn_font),
                    font_size,
                    color: state.palette.text_correct,
                    ..Default::default()
                },
            );
        }
    }

    fn draw_status_bar(&self, state: &State) {
        let status_bar_height = 40.0;

        draw_rectangle(
            0.0,
            screen_height() - status_bar_height,
            screen_width(),
            status_bar_height,
            state.palette.status_bg,
        );

        let progress_bar_x = 0.0;
        let progress_bar_y = screen_height() - status_bar_height;
        let progress = self.widget.progress(&self.round_info);
        draw_line(
            progress_bar_x,
            progress_bar_y,
            (screen_width() as f32 - progress_bar_x) * progress,
            progress_bar_y,
            1.0,
            state.palette.main,
        );

        let style = Style {
            font: Some(&state.cn_font),
            font_size: 20,
            text: state.palette.text_correct, //WHITE,
            background: state.palette.bg_color,
            hover: state.palette.main,
            pressed: state.palette.text_untyped,
            border: BLACK,
            ..Default::default()
        };
        self.back_btn.draw(&style);

        let style = Style {
            font: Some(&state.cn_font),
            font_size: 20,
            text: state.palette.text_correct,
            background: state.palette.status_bg,
            ..Default::default()
        };

        let rect = self.back_btn.rect;
        let space = 10.0;
        let label_w = 150.0;
        let x = screen_width() - label_w - space;
        let y = rect.y + 3.0;

        let mode = state.settings.mode;
        if mode == REPEAT_MODE_VALUE {
            label("重复模式", vec2(x, y), &style);
        } else if mode == SCORE_MODE_VALUE {
            label("刷分模式", vec2(x, y), &style);
        } else {
            label("普通模式", vec2(x, y), &style);
        }

        label(
            &self.time_label_text,
            vec2(x - (label_w + space), y),
            &style,
        );
        label(
            &self.incorrect_label_text,
            vec2(x - (label_w + space) * 2.0, y),
            &style,
        );
        label(
            &self.correct_label_text,
            vec2(x - (label_w + space) * 3.0, y),
            &style,
        );
    }

    pub fn feed_words(&mut self, words: Vec<String>, word_attr_map: HashMap<String, WordAttr>) {
        let mut chars = Vec::<char>::new();
        for (i, word) in words.iter().enumerate() {
            chars.extend(word.chars());
            chars.retain(|c| c.is_ascii_graphic() || *c == ' ');
            if i < words.len() - 1 {
                chars.push(' ');
            }
        }

        self.round_info.reset();
        self.round_info.set_chars(chars);
        self.round_info.word_attr_map = word_attr_map;
        self.reset_widget();
    }

    pub fn handle_input(&mut self, state: &State) -> Option<Action> {
        if self.back_btn.handle_input() {
            self.round_info.pause();
            return Some(Action::Index);
        }

        if is_key_pressed(KeyCode::Escape) {
            if self.round_info.is_paused() {
                clear_input_queue();
                self.round_info.resume();
            } else {
                self.round_info.pause();
            }
            return None;
        }

        if self.round_info.is_paused() || self.round_info.is_finished() {
            return None;
        }

        if is_key_pressed(KeyCode::Enter) {
            return None;
        }

        self.play_initial_word(state);

        while let Some(c) = get_char_pressed() {
            let action = TypingAction::Input(c);
            let result = self.widget.apply_action(action, &self.round_info, state);

            if result == InputResult::Ignored {
                continue;
            }

            // 前面已经检查过 paused 和 finished。
            self.round_info.record(action);

            match result {
                InputResult::Correct { new_word, finished } => {
                    self.round_info.correct_count += 1;

                    if state.settings.is_typing_sound {
                        play_hit_sound(&state.type_sound);
                    }

                    if new_word {
                        self.round_info.words_count += 1;
                        self.speak_word(state);
                    }

                    if finished {
                        self.round_info.finish();
                        clear_input_queue();

                        return Some(Action::ShowResult(self.round_info.clone()));
                    }
                }
                InputResult::Incorrect => {
                    self.round_info.incorrect_count += 1;

                    if state.settings.is_typing_sound {
                        play_hit_sound(&state.miss_sound);
                    }
                }
                InputResult::Ignored => {}
            }
        }

        None
    }

    pub fn resume(&mut self) {
        if self.round_info.is_paused() {
            clear_input_queue();
            self.round_info.resume();
        }
    }
}

fn play_hit_sound(sound: &Sound) {
    play_sound(
        sound,
        PlaySoundParams {
            looped: false,
            volume: 1.0,
        },
    );
}
