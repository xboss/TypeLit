use crate::{
    play_hit_sound, speak_word,
    state::{Action, State},
    typing::{RoundInfo, calc_acc, calc_wpm},
    typing_widget::{InputResult, TypingWidget},
    ui::{Button, Style},
};
use macroquad::prelude::*;

const SEEK_STEP_MS: u64 = 5_000;
const MIN_SPEED: f64 = 0.25;
const MAX_SPEED: f64 = 4.0;
const BAR_HEIGHT: f32 = 40.0;

pub struct ReplayScene {
    widget: TypingWidget,
    round_info: RoundInfo,

    elapsed_ms: f64,
    duration_ms: u64,
    event_index: usize,
    speed: f64,
    playing: bool,
    incorrect_count: i64,

    // Mouse timeline dragging.
    dragging: bool,
    resume_after_drag: bool,

    pending_initial_reading: bool,
    back_btn: Button,
    play_btn: Button,
}

impl ReplayScene {
    pub fn new(round_info: RoundInfo) -> Self {
        debug_assert!(
            round_info
                .typing_events
                .windows(2)
                .all(|pair| pair[0].elapsed_ms <= pair[1].elapsed_ms)
        );

        let last_event_ms = round_info
            .typing_events
            .last()
            .map_or(0, |event| event.elapsed_ms);
        let duration_ms = round_info.elapsed_ms().max(last_event_ms);

        let mut widget = TypingWidget::new();
        widget.reset(&round_info);

        Self {
            widget,
            round_info,
            elapsed_ms: 0.0,
            duration_ms,
            event_index: 0,
            speed: 1.0,
            playing: true,
            incorrect_count: 0,
            dragging: false,
            resume_after_drag: false,

            pending_initial_reading: true,
            back_btn: Button::new("返回", Rect::new(10.0, screen_height() - 34.0, 100.0, 28.0)),
            play_btn: Button::new("播放", Rect::new(10.0, screen_height() - 34.0, 100.0, 28.0)),
        }
    }

    pub fn update(&mut self, dt: f32, state: &State) {
        let dt = if dt.is_finite() { dt.max(0.0) } else { 0.0 };

        if self.pending_initial_reading {
            self.pending_initial_reading = false;
            speak_word(state, &self.round_info, self.widget.current_word());
        }

        if self.playing && !self.dragging {
            self.elapsed_ms = (self.elapsed_ms + f64::from(dt) * 1000.0 * self.speed)
                .min(self.duration_ms as f64);

            self.dispatch_events(state);

            if self.is_finished() {
                self.playing = false;
            }
        }

        // Allow the scrolling animation to settle after pausing or finishing.
        self.widget.update(dt, &self.round_info, state);

        self.back_btn.rect = Rect::new(10.0, screen_height() - 34.0, 80.0, 28.0);

        self.play_btn.rect = Rect::new(
            20.0 + self.back_btn.rect.w,
            screen_height() - 34.0,
            80.0,
            28.0,
        );
        if self.playing {
            self.play_btn.text = "| |".to_string();
        } else {
            self.play_btn.text = ">".to_string();
        }
    }

    fn dispatch_events(&mut self, state: &State) {
        while let Some(event) = self.round_info.typing_events.get(self.event_index).copied() {
            if event.elapsed_ms as f64 > self.elapsed_ms {
                break;
            }

            let result = self
                .widget
                .apply_action(event.action, &self.round_info, state);

            match result {
                InputResult::Correct { new_word, finished } => {
                    if state.settings.is_typing_sound {
                        play_hit_sound(&state.type_sound);
                    }

                    if new_word {
                        speak_word(state, &self.round_info, self.widget.current_word());
                    }
                }
                InputResult::Incorrect => {
                    self.incorrect_count += 1;
                    if state.settings.is_typing_sound {
                        play_hit_sound(&state.miss_sound);
                    }
                }
                InputResult::Ignored => {}
            }

            self.event_index += 1;
        }
    }

    pub fn is_finished(&self) -> bool {
        self.elapsed_ms >= self.duration_ms as f64
            && self.event_index >= self.round_info.typing_events.len()
    }

    pub fn play(&mut self) {
        if self.is_finished() {
            self.restart();
        } else {
            self.playing = true;
        }
    }

    pub fn pause(&mut self) {
        self.playing = false;
    }

    pub fn toggle_play(&mut self) {
        if self.playing {
            self.pause();
        } else {
            self.play();
        }
    }

    pub fn restart(&mut self) {
        self.reset_position();
        self.playing = true;
        self.pending_initial_reading = true;
    }

    fn reset_position(&mut self) {
        self.elapsed_ms = 0.0;
        self.event_index = 0;
        self.incorrect_count = 0;
        self.widget.reset(&self.round_info);
    }

    pub fn seek(&mut self, elapsed_ms: u64, state: &State) {
        self.reset_position();
        self.elapsed_ms = elapsed_ms.min(self.duration_ms) as f64;
        self.dispatch_events(state);
        self.widget.update(0.0, &self.round_info, state);
        self.widget.snap_scroll();

        if self.is_finished() {
            self.playing = false;
        }
    }

    pub fn set_speed(&mut self, speed: f64) {
        if speed.is_finite() {
            self.speed = speed.clamp(MIN_SPEED, MAX_SPEED);
        }
    }

    pub fn progress(&self) -> f32 {
        if self.duration_ms == 0 {
            return if self.is_finished() { 1.0 } else { 0.0 };
        }
        (self.elapsed_ms / self.duration_ms as f64).clamp(0.0, 1.0) as f32
    }

    pub fn correct_count(&self) -> i64 {
        self.widget.char_index() as i64
    }

    pub fn incorrect_count(&self) -> i64 {
        self.incorrect_count
    }

    pub fn wpm(&self) -> f64 {
        calc_wpm(self.correct_count(), self.elapsed_ms as u64)
    }

    pub fn accuracy(&self) -> i64 {
        calc_acc(self.correct_count(), self.incorrect_count)
    }

    pub fn handle_input(&mut self, state: &State) -> Option<Action> {
        if is_key_pressed(KeyCode::Enter) || self.back_btn.handle_input() {
            clear_input_queue();
            return Some(Action::ShowResult(self.round_info.clone()));
        }

        if is_key_pressed(KeyCode::Space) || self.play_btn.handle_input() {
            self.toggle_play();
        }

        // self.handle_timeline_input(state);
        // if self.dragging {
        //     return None;
        // }

        // if is_key_pressed(KeyCode::Space) {
        //     self.toggle_play();
        // }
        // if is_key_pressed(KeyCode::R) {
        //     self.restart();
        // }
        // if is_key_pressed(KeyCode::Left) {
        //     self.seek((self.elapsed_ms as u64).saturating_sub(SEEK_STEP_MS), state);
        // }
        // if is_key_pressed(KeyCode::Right) {
        //     self.seek((self.elapsed_ms as u64).saturating_add(SEEK_STEP_MS), state);
        // }
        // if is_key_pressed(KeyCode::Up) {
        //     self.set_speed(self.speed * 2.0);
        // }
        // if is_key_pressed(KeyCode::Down) {
        //     self.set_speed(self.speed / 2.0);
        // }
        None
    }

    fn timeline_rect(&self) -> Rect {
        Rect::new(
            0.0,
            screen_height() - BAR_HEIGHT - 6.0,
            screen_width(),
            12.0,
        )
    }

    fn handle_timeline_input(&mut self, state: &State) {
        let (x, y) = mouse_position();
        let rect = self.timeline_rect();

        if is_mouse_button_pressed(MouseButton::Left) && rect.contains(vec2(x, y)) {
            self.resume_after_drag = self.playing;
            self.dragging = true;
            self.pause();
            self.seek_from_mouse(x, state);
        } else if self.dragging && is_mouse_button_down(MouseButton::Left) {
            self.seek_from_mouse(x, state);
        }

        if self.dragging && !is_mouse_button_down(MouseButton::Left) {
            self.seek_from_mouse(x, state);
            self.dragging = false;
            self.playing = self.resume_after_drag && !self.is_finished();
            self.resume_after_drag = false;
        }
    }

    fn seek_from_mouse(&mut self, x: f32, state: &State) {
        let fraction = (x / screen_width().max(1.0)).clamp(0.0, 1.0);
        let target = (f64::from(fraction) * self.duration_ms as f64).round() as u64;
        // Avoid rebuilding the same state every frame while the mouse is stationary.
        if target != self.elapsed_ms as u64
            || (self.event_index == 0
                && self
                    .round_info
                    .typing_events
                    .first()
                    .is_some_and(|event| event.elapsed_ms <= target))
        {
            self.seek(target, state);
        }
    }

    pub fn draw(&self, state: &State) {
        clear_background(state.palette.bg_color);
        self.widget.draw(&self.round_info, state);
        self.draw_status_bar(state);
    }

    fn draw_status_bar(&self, state: &State) {
        let width = screen_width();
        let height = screen_height();
        let y = height - BAR_HEIGHT;

        draw_rectangle(0.0, y, width, BAR_HEIGHT, state.palette.status_bg);
        draw_rectangle(0.0, y - 2.0, width, 4.0, state.palette.text_untyped);
        draw_rectangle(
            0.0,
            y - 2.0,
            width * self.progress(),
            4.0,
            state.palette.main,
        );

        let style = Style {
            font: Some(&state.cn_font),
            font_size: 18,
            text: state.palette.text_correct,
            background: state.palette.bg_color,
            hover: state.palette.main,
            pressed: state.palette.text_untyped,
            border: BLACK,
            ..Default::default()
        };
        self.back_btn.draw(&style);
        self.play_btn.draw(&style);

        let status = if self.is_finished() {
            "播放结束"
        } else if self.playing {
            "播放中"
        } else {
            "已暂停"
        };
        let info = format!(
            "{:.1}s / {:.1}s    {:.2}x    WPM: {:.0}    ACC: {}%    正确: {}    错误: {}    {}",
            self.elapsed_ms / 1000.0,
            self.duration_ms as f64 / 1000.0,
            self.speed,
            self.wpm(),
            self.accuracy(),
            self.correct_count(),
            self.incorrect_count(),
            status,
        );

        let dims = measure_text(&info, Some(&state.cn_font), 18, 1.0);
        draw_text_ex(
            &info,
            screen_width() - dims.width - 20.0,
            y + 28.0,
            TextParams {
                font: Some(&state.cn_font),
                font_size: 18,
                color: state.palette.text_correct,
                ..Default::default()
            },
        );
    }
}
