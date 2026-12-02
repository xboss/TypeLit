use crate::{RoundInfo, *};
use macroquad::prelude::*;
use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InputResult {
    Correct { new_word: bool, finished: bool },
    Incorrect,
    Ignored,
}

pub struct TypingWidget {
    char_index: usize,
    error_flags: Vec<bool>,
    current_word: String,

    chars_x: f32,
    chars_y: f32,
    dist_to_center_x: f32,
    chars_font_size: u16,

    last_input_time: f64,

    cursor_color: Color,
}

impl TypingWidget {
    pub fn new() -> Self {
        Self {
            current_word: String::new(),
            char_index: 0,
            error_flags: Vec::new(),
            chars_x: 0.0,
            chars_y: 0.0,
            dist_to_center_x: 0.0,
            chars_font_size: 100,
            last_input_time: get_time(),
            cursor_color: WHITE,
        }
    }

    pub fn reset(&mut self, round: &RoundInfo) {
        self.char_index = 0;
        self.error_flags = vec![false; round.chars().len()];

        self.current_word.clear();
        self.update_current_word(round);

        self.chars_x = screen_width() / 2.0;
        self.chars_y = 0.0;
        self.dist_to_center_x = 0.0;
        self.chars_font_size = 100;
        self.last_input_time = get_time();
    }

    pub fn update(&mut self, dt: f32, round: &RoundInfo, state: &State) {
        // 更新滚动动画和布局
        let center_x = screen_width() / 2.0;

        let chars_dims = measure_text(
            &String::from_iter(round.chars()),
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

        if self.cursor_color == WHITE {
            self.cursor_color = state.palette.main;
        }
    }

    pub fn draw(&self, round: &RoundInfo, state: &State) {
        self.draw_word(round, state);

        if state.settings.is_meaning {
            self.draw_meaning(round, state);
        }

        self.draw_cursor(state);
    }

    fn draw_word(&self, round: &RoundInfo, state: &State) {
        let center_x = screen_width() / 2.0;

        let mut x = self.chars_x;
        let range = 800.0;
        for (i, c) in round.chars().iter().enumerate() {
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
        let mut color = self.cursor_color;
        color.a = cursor_alpha(elapsed, 1.5);
        draw_line(x, y, x + dims.width, y, 5.0, color);
    }

    fn draw_meaning(&self, round: &RoundInfo, state: &State) {
        let Some(meaning) = round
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

    pub fn apply_action(
        &mut self,
        action: TypingAction,
        round: &RoundInfo,
        state: &State,
    ) -> InputResult {
        // 处理打字动作
        match action {
            TypingAction::Input(c) => self.input_char(c, round, state),
            TypingAction::Backspace => InputResult::Ignored,
        }
    }

    fn input_char(&mut self, c: char, round: &RoundInfo, state: &State) -> InputResult {
        // 1. 检查输入合法性
        if !c.is_ascii_graphic() && c != ' ' {
            return InputResult::Ignored;
        }

        // 2. 获取当前期望输入的字符
        let Some(&expected) = round.chars().get(self.char_index) else {
            return InputResult::Ignored;
        };

        // 3. 重置光标闪烁时间
        self.last_input_time = get_time();

        // 4. 处理错误输入
        if c != expected {
            self.error_flags[self.char_index] = true;
            self.cursor_color = state.palette.text_incorrect;
            return InputResult::Incorrect;
        }

        // 5. 清除错误标记
        self.error_flags[self.char_index] = false;

        // 6. 更新滚动目标位置
        let mut buf = [0u8; 4];
        let text = c.encode_utf8(&mut buf);

        let dims = measure_text(text, Some(&state.en_font), self.chars_font_size, 1.0);

        self.dist_to_center_x -= dims.width;

        // 7. 推进打字进度
        self.char_index += 1;

        // 8. 检测是否进入新单词
        let new_word = self.update_current_word(round);

        self.cursor_color = state.palette.main;

        // 9. 返回处理结果
        InputResult::Correct {
            new_word,
            finished: self.char_index == round.chars().len(),
        }
    }

    pub fn progress(&self, round: &RoundInfo) -> f32 {
        if round.chars().is_empty() {
            return 0.0;
        }

        self.char_index as f32 / round.chars().len() as f32
    }

    fn update_current_word(&mut self, round: &RoundInfo) -> bool {
        if let Some(word) = split_word(round.chars(), self.char_index) {
            self.current_word = word;
            true
        } else {
            false
        }
    }

    pub fn current_word(&self) -> &str {
        &self.current_word
    }

    pub fn char_index(&self) -> usize {
        self.char_index
    }

    pub fn snap_scroll(&mut self) {
        self.chars_x = screen_width() / 2.0 + self.dist_to_center_x;
    }
}
