use macroquad::prelude::*;

use crate::{confetti::*, db::*, state::*, typing::*, ui::*};

use std::fmt::Write;

#[derive(Debug, Clone, PartialEq)]
struct SamplePoint {
    point: Vec2,
    wpm_sample: WpmSample,
    x_axis_text: String,
    info_text: String,
}

pub struct ResultScene {
    round_info: Option<RoundInfo>,
    score_text: String,
    wpm_text: String,
    acc_text: String,
    words_count_text: String,
    chars_count_text: String,
    duration_text: String,
    stats: Option<TypingRecord>,
    wpm_samples: Vec<WpmSample>,
    sample_points: Vec<SamplePoint>,
    max_wpm: f64,
    min_wpm: f64,
    top_wpm: i64,

    again_btn: Button,
    next_btn: Button,
    back_btn: Button,
    replay_btn: Button,

    confetti: Confetti,
    confetti_times: usize,
    max_confetti_times: usize,
    confetti_timer: f32,
    message_alpha: f32,
    message_alpha_ad: bool,
}

impl ResultScene {
    pub fn new() -> Self {
        let confetti = Confetti::new();

        Self {
            round_info: None,
            score_text: String::new(),
            wpm_text: String::new(),
            acc_text: String::new(),
            words_count_text: String::new(),
            chars_count_text: String::new(),
            duration_text: String::new(),
            stats: None,
            wpm_samples: Vec::new(),
            sample_points: Vec::new(),
            max_wpm: 0.0,
            min_wpm: 0.0,
            top_wpm: 0,

            again_btn: Button::new("再来一次", Rect::new(0.0, 0.0, 200.0, 50.0)),
            next_btn: Button::new("下一回合", Rect::new(0.0, 0.0, 200.0, 50.0)),
            back_btn: Button::new("返回首页", Rect::new(0.0, 0.0, 200.0, 50.0)),
            replay_btn: Button::new("重放", Rect::new(0.0, 0.0, 200.0, 50.0)),

            confetti,
            confetti_times: 0,
            max_confetti_times: 0,
            confetti_timer: 0.0,
            message_alpha: 0.0,
            message_alpha_ad: true,
        }
    }

    pub fn reset(&mut self) {
        self.round_info = None;
        self.score_text.clear();
        self.wpm_text.clear();
        self.acc_text.clear();
        self.words_count_text.clear();
        self.chars_count_text.clear();
        self.duration_text.clear();
        self.stats = None;
        self.wpm_samples.clear();
        self.sample_points.clear();
        self.max_wpm = 0.0;
        self.min_wpm = 0.0;
        self.top_wpm = 0;

        self.confetti.clear();
        self.confetti_times = 0;
        self.max_confetti_times = 0;
        self.confetti_timer = 0.0;
        self.message_alpha = 0.0;
        self.message_alpha_ad = true;
    }

    pub fn update(&mut self, dt: f32, state: &State) {
        if let Some(stats) = &self.stats {
            self.score_text.clear();
            let _ = write!(self.score_text, "{}", stats.score);

            self.wpm_text.clear();
            let _ = write!(self.wpm_text, "{}", stats.wpm);

            self.acc_text.clear();
            let _ = write!(self.acc_text, "{}", stats.accuracy);

            self.words_count_text.clear();
            let _ = write!(self.words_count_text, "{}", stats.word_count);

            if let Some(round_info) = &self.round_info {
                self.chars_count_text.clear();
                let _ = write!(self.chars_count_text, "{}", round_info.chars().len());
            }
            self.duration_text.clear();
            let _ = write!(self.duration_text, "{}", stats.duration);
        }

        if let Some(round_info) = &self.round_info {
            if self.wpm_samples.is_empty() {
                self.wpm_samples = round_info.wpm_samples();
            }
        }

        self.sample_points.clear();
        let x = screen_width() * 0.1;
        let y = screen_height() * 0.5;
        let width = screen_width() * 0.8;
        let height = screen_height() * 0.4;

        let max_wpm = self
            .wpm_samples
            .iter()
            .map(|s| s.wpm)
            .fold(0.0_f64, f64::max)
            .max(1.0);
        self.max_wpm = max_wpm;
        let max_wpm = (max_wpm / 10.0).ceil() * 10.0;

        let min_wpm = self
            .wpm_samples
            .iter()
            .map(|s| s.wpm)
            .fold(f64::INFINITY, f64::min)
            .max(1.0);
        self.min_wpm = min_wpm;

        let start_ms = if let Some(first) = self.wpm_samples.first() {
            first.elapsed_ms
        } else {
            0
        };
        let end_ms = if let Some(last) = self.wpm_samples.last() {
            last.elapsed_ms
        } else {
            0
        };
        let duration = end_ms.saturating_sub(start_ms).max(1) as f32;

        for wpm_sample in &self.wpm_samples {
            let elapsed = wpm_sample.elapsed_ms - start_ms;
            let x_axis_text = if elapsed % 1000 == 0 {
                format!("{}秒", elapsed / 1000 + 1)
            } else {
                format!("{:.2}秒", elapsed as f64 / 1000 as f64 + 1.0)
            };

            let px = x + elapsed as f32 / duration * width;
            let py = y - (wpm_sample.wpm / max_wpm) as f32 * height;

            self.sample_points.push(SamplePoint {
                x_axis_text,
                wpm_sample: wpm_sample.clone(),
                point: vec2(px, py),
                info_text: format!("wpm:{}", wpm_sample.wpm.round()),
            });
        }

        let space = 30.0;
        let btns_width = self.again_btn.rect.w * 4.0 + space * 3.0;
        let mut x = screen_width() / 2.0 - btns_width / 2.0;
        let y = screen_height() - 120.0;
        self.back_btn.rect.x = x;
        self.back_btn.rect.y = y;

        x += self.back_btn.rect.w + space;
        self.replay_btn.rect.x = x;
        self.replay_btn.rect.y = y;

        x += self.replay_btn.rect.w + space;
        self.again_btn.rect.x = x;
        self.again_btn.rect.y = y;

        x += self.again_btn.rect.w + space;
        self.next_btn.rect.x = x;
        self.next_btn.rect.y = y;

        self.confetti.update(dt);
        self.confetti_timer += dt;
        let confetti_interval = 1.0;
        if self.confetti_times < self.max_confetti_times && self.confetti_timer >= confetti_interval
        {
            self.confetti_timer = 0.0;
            self.confetti_times += 1;

            let sw = screen_width();
            let sh = screen_height();
            // 左侧向右上方喷射
            self.confetti.burst(
                vec2(sw * 0.1, sh * 0.5),
                -60.0_f32.to_radians(),
                70.0_f32.to_radians(),
                100,
            );
            // 右侧向左上方喷射
            self.confetti.burst(
                vec2(sw * 0.9, sh * 0.5),
                -120.0_f32.to_radians(),
                70.0_f32.to_radians(),
                100,
            );
        }

        if self.message_alpha < 1.0 && self.message_alpha_ad {
            self.message_alpha += dt * 0.5;
            if self.message_alpha >= 1.0 {
                self.message_alpha_ad = false;
            }
        } else {
            self.message_alpha -= dt * 0.5;
            if self.message_alpha <= 0.5 {
                self.message_alpha_ad = true;
            }
        }
    }

    // 因为self.confetti.draw方法要可变借用，所以方法签名用mut借用了
    pub fn draw(&mut self, state: &State) {
        clear_background(state.palette.bg_color);

        let center_y = screen_height() / 2.0;

        let name_style = Style {
            font: Some(&state.cn_font),
            font_size: 16,
            text: state.palette.text_correct,
            background: state.palette.bg_color,
            ..Default::default()
        };
        let value_style = Style {
            font: Some(&state.cn_font),
            font_size: 26,
            text: state.palette.main,
            background: state.palette.bg_color,
            ..Default::default()
        };

        let mut x = screen_width() * 0.2;
        let y = center_y + 60.0;
        let vspace = 30.0;
        let hspace = 150.0;

        label("模式", vec2(x, y), &name_style);
        let mode = state.settings.mode;
        if mode == REPEAT_MODE_VALUE {
            label("重复", vec2(x, y + vspace), &value_style);
        } else if mode == SCORE_MODE_VALUE {
            label("刷分", vec2(x, y + vspace), &value_style);
        } else {
            label("普通", vec2(x, y + vspace), &value_style);
        }

        x += hspace;
        label("分数", vec2(x, y), &name_style);
        label(&self.score_text, vec2(x, y + vspace), &value_style);

        x += hspace;
        label("WPM", vec2(x, y), &name_style);
        label(&self.wpm_text, vec2(x, y + vspace), &value_style);

        x += hspace;
        label("准确率", vec2(x, y), &name_style);
        label(&self.acc_text, vec2(x, y + vspace), &value_style);

        x += hspace;
        label("单词数", vec2(x, y), &name_style);
        label(&self.words_count_text, vec2(x, y + vspace), &value_style);

        x += hspace;
        label("字符数", vec2(x, y), &name_style);
        label(&self.chars_count_text, vec2(x, y + vspace), &value_style);

        x += hspace;
        label("用时", vec2(x, y), &name_style);
        label(&self.duration_text, vec2(x, y + vspace), &value_style);

        self.draw_chart(state);

        let style = Style {
            font: Some(&state.cn_font),
            font_size: 20,
            text: state.palette.text_correct, //WHITE,
            background: state.palette.status_bg,
            hover: state.palette.main,
            pressed: state.palette.text_untyped,
            border: BLACK,
            ..Default::default()
        };
        self.back_btn.draw(&style);
        self.replay_btn.draw(&style);
        self.again_btn.draw(&style);
        self.next_btn.draw(&style);

        let mut color = state.palette.main;
        color.a = self.message_alpha;
        let style = Style {
            font: Some(&state.cn_font),
            font_size: 16,
            text: color,
            background: state.palette.bg_color,
            ..Default::default()
        };

        let x = screen_width() * 0.1;
        if let Some(stats) = &self.stats {
            let mut i = 1.0;
            self.max_confetti_times = 0;
            if stats.wpm > self.top_wpm {
                label("创造WPM新纪录", vec2(x, y + vspace * i), &style);
                i += 1.0;
                self.max_confetti_times += 1;
            }
            if stats.score == 100 {
                label("满分通关", vec2(x, y + vspace * i), &style);
                i += 1.0;
                self.max_confetti_times += 1;
            }
            if stats.accuracy == 100 && state.settings.mode != SCORE_MODE_VALUE {
                label("无伤通关", vec2(x, y + vspace * i), &style);
                self.max_confetti_times += 1;
            }
        }

        self.confetti.draw();
    }

    fn draw_chart(&self, state: &State) {
        let Some(_) = &self.round_info else {
            return;
        };

        if self.wpm_samples.is_empty() {
            return;
        }

        let x = screen_width() * 0.1;
        let y = screen_height() * 0.5;

        let width = screen_width() * 0.8;
        let height = screen_height() * 0.4;

        let color = state.palette.main;
        let thickness = 2.0;

        let axis_style = Style {
            font: Some(&state.cn_font),
            font_size: 12,
            text: state.palette.text_untyped,
            background: state.palette.bg_color,
            ..Default::default()
        };

        draw_line(
            x - 15.0,
            y,
            x + width + 30.0,
            y,
            1.0,
            state.palette.status_bg,
        );
        label("时间", vec2(x + width + 50.0, y - 5.0), &axis_style);
        label("0", vec2(x - 40.0, y - 5.0), &axis_style);
        draw_line(
            x,
            y + 15.0,
            x,
            y - height - 30.0,
            1.0,
            state.palette.status_bg,
        );
        label("WPM", vec2(x - 10.0, y - height - 50.0), &axis_style);

        let mut info_bg_color = BLACK;
        info_bg_color.a = 0.8;
        let info_style = Style {
            font: Some(&state.cn_font),
            font_size: 20,
            text: state.palette.main,
            background: info_bg_color,
            ..Default::default()
        };

        let mut points: Vec<Vec2> = Vec::new();

        let r = 3.0;
        for sp in &self.sample_points {
            points.push(sp.point);
            draw_circle(sp.point.x, sp.point.y, r, color);
            label(&sp.x_axis_text, vec2(sp.point.x, y + 20.0), &axis_style);
            if sp.wpm_sample.wpm as i64 == self.max_wpm as i64
                || sp.wpm_sample.wpm as i64 == self.min_wpm as i64
            {
                draw_line(
                    x - 15.0,
                    sp.point.y,
                    x + width + 30.0,
                    sp.point.y,
                    1.0,
                    state.palette.status_bg,
                );
                label(
                    &format!("{}", sp.wpm_sample.wpm.round()),
                    vec2(x - 40.0, sp.point.y - 5.0),
                    &axis_style,
                );
            }
        }

        // 绘制平滑曲线
        draw_smooth_line(&points, thickness, color);
        for sp in &self.sample_points {
            let mouse_pos = mouse_position();
            if (mouse_pos.0 - sp.point.x).abs() <= r * 2.0
                && (mouse_pos.1 - sp.point.y).abs() <= r * 2.0
            {
                label(
                    &sp.info_text,
                    vec2(mouse_pos.0 + 10.0, mouse_pos.1),
                    &info_style,
                );
            }
        }
    }

    pub fn handle_input(&mut self, state: &State) -> Option<Action> {
        if is_key_pressed(KeyCode::Enter) || self.next_btn.handle_input() {
            clear_input_queue();
            if state.settings.mode == SCORE_MODE_VALUE {
                if let Some(stats) = &self.stats {
                    if stats.score != 100 {
                        return Some(Action::RestartTyping);
                    }
                }
            }
            self.reset();
            return Some(Action::StartTyping);
        }

        if self.back_btn.handle_input() || is_key_pressed(KeyCode::B) {
            return Some(Action::Index);
        }
        if self.replay_btn.handle_input() || is_key_pressed(KeyCode::P) {
            if let Some(round_info) = &self.round_info {
                return Some(Action::Replay(round_info.clone()));
            } else {
                return None;
            }
        }
        if self.again_btn.handle_input() || is_key_pressed(KeyCode::R) {
            clear_input_queue();
            return Some(Action::RestartTyping);
        }
        // if self.next_btn.handle_input() {
        //     clear_input_queue();
        //     if state.settings.mode == SCORE_MODE_VALUE {
        //         if let Some(stats) = &self.stats {
        //             if stats.score != 100 {
        //                 return Some(Action::RestartTyping);
        //             }
        //         }
        //     }
        //     self.reset();
        //     return Some(Action::StartTyping);
        // }
        None
    }

    pub fn set_round_info(&mut self, round_info: RoundInfo, state: &State) {
        let results = round_info.word_results();
        for result in results {
            if let Some(id) = result.id {
                if result.incorrect_count > 0 {
                    let _ = state.db.update_word_stat(id, false);
                } else {
                    let _ = state.db.update_word_stat(id, true);
                }
            }
        }

        if let Ok(Some(top)) = state.db.get_top_wpm() {
            self.top_wpm = top.wpm;
        };

        let typing_record = round_info.stats(state);
        let _ = state.db.insert_typing_record(&typing_record);
        self.stats = Some(typing_record);
        self.round_info = Some(round_info);
    }
}
