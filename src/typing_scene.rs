use crate::{Action, SettingsOrigin, State, state::*, typing::*, ui::*};
use macroquad::{
    audio::{PlaySoundParams, Sound, play_sound},
    prelude::*,
};
use std::{collections::HashMap, fmt::Write};

pub struct TypingScene {
    current_word: String,

    char_index: usize,
    cursor_index: usize,
    error_flags: Vec<bool>,

    chars_x: f32,
    chars_y: f32,
    dist_to_center_x: f32,
    chars_font_size: u16,

    last_input_time: f64,

    last_word_index: Option<usize>,

    round_info: RoundInfo,

    back_btn: Button,
    time_label_text: String,
    correct_label_text: String,
    incorrect_label_text: String,
}

impl TypingScene {
    pub fn new() -> Self {
        Self {
            current_word: String::new(),

            char_index: 0,
            cursor_index: 0,
            error_flags: Vec::new(),

            chars_x: 0.0,
            chars_y: 0.0,
            dist_to_center_x: 0.0,
            chars_font_size: 100,

            last_input_time: get_time(),
            last_word_index: None,

            round_info: RoundInfo::new(),

            back_btn: Button::new("返回", Rect::new(10.0, screen_height() - 34.0, 100.0, 28.0)),
            time_label_text: String::new(),
            correct_label_text: String::new(),
            incorrect_label_text: String::new(),
        }
    }

    pub fn reset(&mut self) {
        self.current_word.clear();
        self.char_index = 0;
        self.cursor_index = 0;
        self.error_flags.clear();
        self.chars_x = 0.0;
        self.chars_y = 0.0;
        self.dist_to_center_x = 0.0;
        self.chars_font_size = 100;
        self.last_input_time = get_time();
        self.round_info.reset();
        self.time_label_text.clear();
        self.correct_label_text.clear();
        self.incorrect_label_text.clear();
        self.last_word_index = None;
    }

    pub fn again(&mut self) {
        self.current_word.clear();
        self.char_index = 0;
        self.cursor_index = 0;
        self.error_flags = vec![false; self.round_info.chars().len()];
        self.chars_x = 0.0;
        self.chars_y = 0.0;
        self.dist_to_center_x = 0.0;
        self.chars_font_size = 100;
        self.last_input_time = get_time();
        self.time_label_text.clear();
        self.correct_label_text.clear();
        self.incorrect_label_text.clear();
        self.last_word_index = None;
        self.round_info.again();
    }

    pub fn update(&mut self, dt: f32, state: &State) {
        let center_x = screen_width() / 2.0;

        let chars_dims = measure_text(
            &String::from_iter(self.round_info.chars()),
            Some(&state.en_font),
            self.chars_font_size,
            1.0,
        );
        self.chars_y = screen_height() / 2.0 - chars_dims.height + chars_dims.offset_y;

        if self.dist_to_center_x != 0.0 {
            let target = vec2(center_x + self.dist_to_center_x, self.chars_y);
            let mut pos = vec2(self.chars_x, self.chars_y);
            pos = pos.lerp(target, 1.0 - (-10.0 * dt).exp());
            self.chars_x = pos.x;
        } else {
            self.chars_x = center_x + self.dist_to_center_x;
        }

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

        // speak word
        if self.last_word_index != Some(self.char_index) {
            if let Some(word) = split_word(self.round_info.chars(), self.char_index) {
                self.last_word_index = Some(self.char_index);
                // TODO: 这段代码仍然位于 update() 中，如果 handle_input() 在一帧内处理了多个字符，光标可能直接越过单词起始位置，导致漏计和漏播
                self.round_info.words_count += 1;
                let word_attr = self.round_info.word_attr_map.get(&word);
                if let Some(sound) = word_attr.and_then(|attr| attr.us_sound.as_ref()) {
                    if state.settings.is_reading {
                        play_sound(
                            &sound,
                            PlaySoundParams {
                                looped: false,
                                volume: 1.8,
                            },
                        );
                    }
                }

                self.current_word = word;
            }
        }
    }

    pub fn draw(&self, state: &State) {
        clear_background(state.palette.bg_color);

        let center_x = screen_width() / 2.0;
        let center_y = screen_height() / 2.0;

        // draw word
        self.draw_word(state);

        // draw meaning
        if state.settings.is_meaning {
            self.draw_meaning(state);
        }

        // draw cursor
        self.draw_cursor(state);

        // draw statusbar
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

    fn draw_word(&self, state: &State) {
        let center_x = screen_width() / 2.0;

        let mut x = self.chars_x;
        let range = 800.0;
        for (i, c) in self.round_info.chars().iter().enumerate() {
            let mut cbuf = [0u8; 4];
            let s: &str = c.encode_utf8(&mut cbuf);
            let dims = measure_text(&s, Some(&state.en_font), self.chars_font_size, 1.0);
            x -= dims.width / 2.0;

            let mut color = if i < self.char_index {
                state.palette.text_correct
            } else if self.error_flags[i] {
                state.palette.text_incorrect
            } else {
                state.palette.text_untyped
            };

            color.a = (1.0 - (x - center_x).abs() / range).clamp(0.0, 1.0);
            draw_text_ex(
                &s,
                x,
                self.chars_y,
                TextParams {
                    font: Some(&state.en_font),
                    font_size: self.chars_font_size,
                    color,
                    ..Default::default()
                },
            );
            x += dims.width / 2.0 + dims.width;
        }
    }

    fn draw_cursor(&self, state: &State) {
        let center_x = screen_width() / 2.0;
        let center_y = screen_height() / 2.0;

        let dims = measure_text("W", Some(&state.en_font), self.chars_font_size, 1.0);
        let x = center_x - dims.width / 2.0;
        let y = center_y + 5.0;
        let elapsed = get_time() - self.last_input_time;
        let mut color = state.palette.main;
        color.a = cursor_alpha(elapsed, 1.5);
        draw_line(x, y, x + dims.width, y, 5.0, color);
    }

    fn draw_meaning(&self, state: &State) {
        let Some(meaning) = self
            .round_info
            .word_attr_map
            .get(&self.current_word)
            .and_then(|attr| attr.meaning.as_ref())
        else {
            return;
        };

        let center_y = screen_height() / 2.0;

        let font_size = 20_u16;
        let line_spacing = 1.5;
        let dimensions = measure_multiline_text(
            meaning,
            Some(&state.cn_font),
            font_size,
            1.0,
            Some(line_spacing),
        );

        let width = screen_width();
        let available_width = (width * 0.8).max(1.0);
        let max_width = dimensions.width.min(available_width).max(1.0);

        let mut y = center_y + 60.0;
        let wrapped = wrap_text(meaning, Some(&state.cn_font), font_size, 1.0, max_width);

        for line in wrapped.lines() {
            let dims = measure_text(line, Some(&state.cn_font), font_size, 1.0);
            let max_width = (width as f32 - 600.0).min(dims.width);
            let x = (width as f32 - max_width) / 2.0;
            draw_text_ex(
                &line,
                x,
                y,
                TextParams {
                    font: Some(&state.cn_font),
                    font_size: font_size,
                    color: state.palette.text_correct,
                    ..Default::default()
                },
            );
            y += font_size as f32 * line_spacing;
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
        let progress = if self.round_info.chars().len() <= 0 {
            0.0
        } else {
            self.char_index as f32 / self.round_info.chars().len() as f32
        };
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

        self.error_flags = vec![false; chars.len()];

        self.round_info.set_chars(chars);
        self.round_info.word_attr_map = word_attr_map;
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

        if self.round_info.is_paused() {
            return None;
        }

        if is_key_pressed(KeyCode::Enter) {
            return None;
        }

        while let Some(c) = get_char_pressed() {
            if self.char_index == self.round_info.chars().len() {
                continue;
            }
            if c.is_control() || (!c.is_ascii_graphic() && c != ' ') {
                continue;
            }
            self.round_info.record(TypingAction::Input(c));
            if c == self.round_info.chars()[self.char_index] {
                // correct
                self.error_flags[self.char_index] = false;
                self.round_info.correct_count += 1;
                let mut cbuf = [0u8; 4];
                let s: &str = c.encode_utf8(&mut cbuf);
                let dims = measure_text(&s, Some(&state.en_font), self.chars_font_size, 1.0);

                self.dist_to_center_x -= dims.width;

                self.char_index += 1;
                self.cursor_index += 1;
                self.last_input_time = get_time();

                if state.settings.is_typing_sound {
                    play_hit_sound(&state.type_sound);
                }

                if self.char_index == self.round_info.chars().len() {
                    self.round_info.finish();
                    clear_input_queue();
                    return Some(Action::ShowResult(self.round_info.clone()));
                }
            } else {
                // incorrect
                self.error_flags[self.char_index] = true;
                self.round_info.incorrect_count += 1;
                self.last_input_time = get_time();
                if state.settings.is_typing_sound {
                    play_hit_sound(&state.miss_sound);
                }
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

fn cursor_alpha(elapsed: f64, duration: f64) -> f32 {
    let t = (elapsed % duration) / duration;
    // 从完全显示开始
    ((t * std::f64::consts::TAU).cos() * 0.5 + 0.5) as f32
}

fn is_word_char(chars: &[char], index: usize) -> bool {
    let Some(&c) = chars.get(index) else {
        return false;
    };

    if c.is_ascii_alphabetic() {
        return true;
    }

    matches!(c, '\'' | '’' | '-')
        && index > 0
        && chars[index - 1].is_ascii_alphabetic()
        && chars
            .get(index + 1)
            .is_some_and(|c| c.is_ascii_alphabetic())
}

fn split_word(chars: &[char], index: usize) -> Option<String> {
    if !chars.get(index).is_some_and(|c| c.is_ascii_alphabetic()) {
        return None;
    }

    if index > 0 && is_word_char(chars, index - 1) {
        return None;
    }
    let mut end = index + 1;

    while is_word_char(chars, end) {
        end += 1;
    }

    Some(chars[index..end].iter().collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_split_word() {
        println!("---test start.");
        let text =
            "Compilation n''''t a----c don't hello-world k.p   started at Wed Nov 25 18:09:10 ko";
        println!("text len: {}", text.len());
        let chars: Vec<char> = text.chars().collect();
        for i in (0..chars.len()) {
            // println!("i: {}", i);
            if let Some(word) = split_word(&chars, i) {
                println!("{word}");
            };
        }
        println!("---test end.");
    }
}
