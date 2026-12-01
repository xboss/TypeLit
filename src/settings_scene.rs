use macroquad::prelude::*;

use crate::{state, state::*, ui::*};

pub const ALL_CEFRS: [CEFR; 6] = [CEFR::A1, CEFR::A2, CEFR::B1, CEFR::B2, CEFR::C1, CEFR::C2];

pub const ALL_TAGS: [TAG; 19] = [
    TAG::ARTS,
    TAG::CITY,
    TAG::DAILY,
    TAG::ECONOMY,
    TAG::EDUCATION,
    TAG::EMOTION,
    TAG::ENVIRONMENT,
    TAG::GOVERNMENT,
    TAG::HEALTH,
    TAG::HISTORY,
    TAG::MEDIA,
    TAG::NATURE,
    TAG::SCIENCE,
    TAG::SOCIETY,
    TAG::SPORT,
    TAG::TECHNOLOGY,
    TAG::THINKING,
    TAG::TRAVEL,
    TAG::WORK,
];

pub struct SettingsScene {
    indicator_index: usize,

    cat1_btn: Button,
    cat2_btn: Button,
    cat3_btn: Button,

    back_btn: Button,
    index_btn: Button,
    reset_btn: Button,

    mode_sel: Selector<i64>,
    words_sel: Selector<usize>,
    wpm_sel: Selector<usize>,
    is_sel_opening: bool,
    reading_sel: Selector<bool>,
    typing_sound_sel: Selector<bool>,
    meaning_chk: Checkbox<bool>,
    fps_chk: Checkbox<bool>,

    cefr_chks: Vec<Checkbox<CEFR>>,
    tag_chks: Vec<Checkbox<TAG>>,

    pub origin: SettingsOrigin,
}

impl SettingsScene {
    pub fn new() -> Self {
        let btn_width = 200.0;
        let btn_height = 50.0;
        let rect = Rect::new(0.0, 0.0, 200.0, 40.0);
        let mode_sel = Selector::new(
            [
                ("普通模式", NORMAL_MODE_VALUE),
                ("重复模式", REPEAT_MODE_VALUE),
                ("刷分模式", SCORE_MODE_VALUE),
            ],
            rect,
        );

        let words_sel = Selector::new(
            [
                ("3", 3),
                ("5", 5),
                ("10", 10),
                ("15", 15),
                ("20", 20),
                ("30", 30),
                ("50", 50),
                ("100", 100),
            ],
            rect,
        );

        let wpm_sel = Selector::new(
            [
                ("20", 20),
                ("30", 30),
                ("40", 40),
                ("50", 50),
                ("60", 60),
                ("70", 70),
                ("80", 80),
                ("90", 90),
                ("100", 100),
                ("110", 110),
                ("120", 120),
                ("130", 130),
                ("140", 140),
                ("150", 150),
                ("160", 160),
                ("170", 170),
                ("180", 180),
                ("190", 190),
                ("200", 200),
            ],
            rect,
        );

        let reading_sel = Selector::new([("美音朗读", true), ("语音朗读关", false)], rect);
        let typing_sound_sel = Selector::new([("默认打字音效", true), ("打字音效关", false)], rect);

        let meaning_chk = Checkbox::new("中文解释", true, true, rect);
        let fps_chk = Checkbox::new("锁定60帧", true, true, rect);

        let mut cefr_chks: Vec<Checkbox<CEFR>> = Vec::new();
        for cefr in ALL_CEFRS {
            let chk = Checkbox::new(cefr.value(), cefr, false, Rect::new(0.0, 0.0, 100.0, 50.0));
            cefr_chks.push(chk);
        }

        let mut tag_chks: Vec<Checkbox<TAG>> = Vec::new();
        for tag in ALL_TAGS {
            let chk = Checkbox::new(tag.value(), tag, false, Rect::new(0.0, 0.0, 100.0, 50.0));
            tag_chks.push(chk);
        }

        Self {
            indicator_index: 0,

            cat1_btn: Button::new("基本设置", Rect::new(0.0, 0.0, btn_width, btn_height)),
            cat2_btn: Button::new("词库", Rect::new(0.0, 0.0, btn_width, btn_height)),
            cat3_btn: Button::new("其它", Rect::new(0.0, 0.0, btn_width, btn_height)),

            back_btn: Button::new("返回", Rect::new(0.0, 0.0, btn_width, btn_height)),
            index_btn: Button::new("主菜单", Rect::new(0.0, 0.0, btn_width, btn_height)),
            reset_btn: Button::new("重置", Rect::new(0.0, 0.0, btn_width, btn_height)),

            mode_sel,
            words_sel,
            wpm_sel,
            reading_sel,
            typing_sound_sel,
            meaning_chk,
            origin: SettingsOrigin::Index,
            is_sel_opening: false,
            fps_chk,

            cefr_chks,
            tag_chks,
        }
    }

    pub fn update(&mut self, dt: f32, state: &State) {
        let center_x = screen_width() / 2.0;
        let btn_space = 30.0;
        let menu_space = 100.0;
        let menu_w = self.cat1_btn.rect.w + self.cat2_btn.rect.w + menu_space;
        let mut x = center_x - menu_w / 2.0;
        let mut y = screen_height() * 0.1;
        self.cat1_btn.rect.x = x;
        self.cat1_btn.rect.y = y;

        x += self.cat1_btn.rect.w + menu_space;
        self.cat2_btn.rect.x = x;
        self.cat2_btn.rect.y = y;

        if self.indicator_index == 0 {
            self.update_cat1(dt, state);

            self.is_sel_opening = self.mode_sel.is_open()
                || self.words_sel.is_open()
                || self.wpm_sel.is_open()
                || self.reading_sel.is_open()
                || self.typing_sound_sel.is_open()
        } else if self.indicator_index == 1 {
            self.update_cat2(dt, state);
        }

        let bottom_btn_w =
            self.index_btn.rect.w + self.reset_btn.rect.w + self.back_btn.rect.w + btn_space * 2.0;
        x = center_x - bottom_btn_w / 2.0;
        y = screen_height() * 0.9 - self.index_btn.rect.h;
        self.index_btn.rect.x = x;
        self.index_btn.rect.y = y;
        x += self.index_btn.rect.w + btn_space;
        self.reset_btn.rect.x = x;
        self.reset_btn.rect.y = y;
        x += self.reset_btn.rect.w + btn_space;
        self.back_btn.rect.x = x;
        self.back_btn.rect.y = y;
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
        self.cat1_btn.draw(&style);
        self.cat2_btn.draw(&style);

        self.index_btn.draw(&style);
        self.reset_btn.draw(&style);
        self.back_btn.draw(&style);

        self.draw_indicator(state);

        if self.indicator_index == 0 {
            self.draw_cat1(state);
        } else if self.indicator_index == 1 {
            self.draw_cat2(state);
        }
    }

    fn draw_indicator(&self, state: &State) {
        let gap = 5.0;
        let height = 20.0;
        let width = 20.0;
        let mut rect = self.cat1_btn.rect;
        if self.indicator_index == 1 {
            rect = self.cat2_btn.rect;
        } else if self.indicator_index == 2 {
            rect = self.cat3_btn.rect;
        }
        let mid_x = rect.x + rect.w / 2.0;
        let v1 = vec2(mid_x, rect.y - gap); // 下顶点
        let v2 = vec2(mid_x - width / 2.0, rect.y - gap - height);
        let v3 = vec2(mid_x + width / 2.0, rect.y - gap - height);
        draw_triangle(v1, v2, v3, state.palette.main);
    }

    pub fn handle_input(&mut self, state: &mut State) -> Option<Action> {
        if self.cat1_btn.handle_input() {
            self.indicator_index = 0;
            return None;
        }
        if self.cat2_btn.handle_input() {
            self.indicator_index = 1;
            return None;
        }
        if self.cat3_btn.handle_input() {
            self.indicator_index = 2;
            return None;
        }
        if self.index_btn.handle_input() {
            return Some(Action::Index);
        }
        if self.reset_btn.handle_input() {
            state.settings = state::Settings::default();
            return None;
        }
        if self.back_btn.handle_input() {
            return match self.origin {
                SettingsOrigin::Index => Some(Action::Index),
                SettingsOrigin::Typing => {
                    clear_input_queue();
                    Some(Action::ContinueTyping)
                }
            };
        }

        if self.indicator_index == 0 {
            return self.handle_cat1_input(state);
        }

        if self.indicator_index == 1 {
            return self.handle_cat2_input(state);
        }

        None
    }

    fn update_cat1(&mut self, dt: f32, state: &State) {
        let center_x = screen_width() / 2.0;
        let space = 20.0;
        let sel_width = self.mode_sel.rect.w;
        let sel_height = self.mode_sel.rect.h;

        let x = center_x - sel_width / 2.0;
        let mut y = self.cat1_btn.rect.y + self.cat1_btn.rect.h + space * 2.0;
        self.mode_sel.layout(Rect::new(x, y, sel_width, sel_height));

        y = self.mode_sel.rect.y + self.mode_sel.rect.h + space;
        self.words_sel.rect.x = x;
        self.words_sel.rect.y = y;

        y = self.words_sel.rect.y + self.words_sel.rect.h + space;
        self.wpm_sel.rect.x = x;
        self.wpm_sel.rect.y = y;

        y = self.wpm_sel.rect.y + self.wpm_sel.rect.h + space;
        self.reading_sel.rect.x = x;
        self.reading_sel.rect.y = y;

        y = self.reading_sel.rect.y + self.reading_sel.rect.h + space;
        self.typing_sound_sel.rect.x = x;
        self.typing_sound_sel.rect.y = y;

        y = self.typing_sound_sel.rect.y + self.typing_sound_sel.rect.h + space;
        self.meaning_chk.rect.x = x;
        self.meaning_chk.rect.y = y;

        y = self.meaning_chk.rect.y + self.meaning_chk.rect.h + space * 0.5;
        self.fps_chk.rect.x = x;
        self.fps_chk.rect.y = y;

        let settings = &state.settings;
        let idx = self
            .mode_sel
            .options()
            .iter()
            .position(|(_, v)| *v == settings.mode)
            .unwrap_or(0);
        self.mode_sel.select(idx);
        let idx = self
            .words_sel
            .options()
            .iter()
            .position(|(_, v)| *v == settings.words_count_per_round)
            .unwrap_or(0);
        self.words_sel.select(idx);
        let idx = self
            .wpm_sel
            .options()
            .iter()
            .position(|(_, v)| *v == settings.target_wpm)
            .unwrap_or(0);
        self.wpm_sel.select(idx);
        let idx = self
            .reading_sel
            .options()
            .iter()
            .position(|(_, v)| *v == settings.is_reading)
            .unwrap_or(0);
        self.reading_sel.select(idx);
        let idx = self
            .typing_sound_sel
            .options()
            .iter()
            .position(|(_, v)| *v == settings.is_typing_sound)
            .unwrap_or(0);
        self.typing_sound_sel.select(idx);

        self.meaning_chk.checked = settings.is_meaning;
        self.fps_chk.checked = settings.is_fps_locking;
    }

    fn draw_cat1(&self, state: &State) {
        let label_style = Style {
            font: Some(&state.cn_font),
            font_size: 14,
            text: state.palette.text_untyped,
            background: state.palette.bg_color,
            ..Default::default()
        };

        let x = self.mode_sel.rect.x + self.mode_sel.rect.w + 10.0;
        let mut y = self.mode_sel.rect.y + 12.0;

        label("模式", vec2(x, y), &label_style);

        y = self.words_sel.rect.y + 12.0;
        label("每一轮的单词数量", vec2(x, y), &label_style);

        y = self.wpm_sel.rect.y + 12.0;
        label("目标WPM，用来计算分数", vec2(x, y), &label_style);

        let sel_style = Style {
            font: Some(&state.cn_font),
            font_size: 20,
            text: state.palette.text_correct,
            background: state.palette.status_bg,
            hover: state.palette.main,
            pressed: state.palette.text_untyped,
            border: BLACK,
            accent: WHITE,
            ..Default::default()
        };
        let mut color = state.palette.main;
        color.a = 0.8;
        let chk_style = Style {
            font: Some(&state.cn_font),
            font_size: 20,
            text: state.palette.text_correct,
            background: state.palette.status_bg,
            hover: color,
            pressed: state.palette.text_untyped,
            border: BLACK,
            accent: state.palette.main,
            ..Default::default()
        };
        self.meaning_chk.draw(&chk_style);
        self.fps_chk.draw(&chk_style);
        self.typing_sound_sel.draw(&sel_style);
        self.reading_sel.draw(&sel_style);
        self.wpm_sel.draw(&sel_style);
        self.words_sel.draw(&sel_style);
        self.mode_sel.draw(&sel_style);
    }

    pub fn handle_cat1_input(&mut self, state: &mut State) -> Option<Action> {
        if (!self.is_sel_opening || self.mode_sel.is_open()) && self.mode_sel.handle_input() {
            if let Some(value) = self.mode_sel.selected() {
                state.settings.mode = *value;
            }
            return None;
        }
        if (!self.is_sel_opening || self.words_sel.is_open()) && self.words_sel.handle_input() {
            if let Some(value) = self.words_sel.selected() {
                state.settings.words_count_per_round = *value;
            }
            return None;
        }
        if (!self.is_sel_opening || self.wpm_sel.is_open()) && self.wpm_sel.handle_input() {
            if let Some(value) = self.wpm_sel.selected() {
                state.settings.target_wpm = *value;
            }
            return None;
        }

        if (!self.is_sel_opening || self.reading_sel.is_open()) && self.reading_sel.handle_input() {
            if let Some(value) = self.reading_sel.selected() {
                state.settings.is_reading = *value;
            }
            return None;
        }

        if (!self.is_sel_opening || self.typing_sound_sel.is_open())
            && self.typing_sound_sel.handle_input()
        {
            if let Some(value) = self.typing_sound_sel.selected() {
                state.settings.is_typing_sound = *value;
            }
            return None;
        }

        if !self.is_sel_opening && self.meaning_chk.handle_input() {
            if self.meaning_chk.checked {
                state.settings.is_meaning = true;
            } else {
                state.settings.is_meaning = false;
            }
            return None;
        }

        if !self.is_sel_opening && self.fps_chk.handle_input() {
            if self.fps_chk.checked {
                state.settings.is_fps_locking = true;
            } else {
                state.settings.is_fps_locking = false;
            }
            return None;
        }

        None
    }

    fn update_cat2(&mut self, dt: f32, state: &State) {
        let space = 30.0;

        let mut x = self.cat1_btn.rect.x;
        let mut y = self.cat1_btn.rect.y + self.cat1_btn.rect.h + space * 2.0;

        let settings = &state.settings;

        for (i, chk) in self.cefr_chks.iter_mut().enumerate() {
            chk.rect.x = x;
            chk.rect.y = y;
            x += chk.rect.w + 10.0;
            if (i + 1) % 5 == 0 && i != 0 {
                x = self.cat1_btn.rect.x;
                y += chk.rect.h + 10.0;
            }

            if settings.cefrs.contains(&chk.value) {
                chk.checked = true;
            } else {
                chk.checked = false;
            }
        }

        let mut x = self.cat1_btn.rect.x;
        let mut y = self.cefr_chks[self.cefr_chks.len() - 1].rect.y
            + self.cefr_chks[self.cefr_chks.len() - 1].rect.h
            + space * 2.0;
        for (i, chk) in self.tag_chks.iter_mut().enumerate() {
            chk.rect.x = x;
            chk.rect.y = y;
            x += chk.rect.w + 10.0;
            if (i + 1) % 5 == 0 && i != 0 {
                x = self.cat1_btn.rect.x;
                y += chk.rect.h + 10.0;
            }
            if settings.tags.contains(&chk.value) {
                chk.checked = true;
            } else {
                chk.checked = false;
            }
        }
    }

    fn draw_cat2(&self, state: &State) {
        let space = 30.0;

        let x = self.cat1_btn.rect.x;
        let mut y = self.cat1_btn.rect.y + self.cat1_btn.rect.h + space;

        let label_style = Style {
            font: Some(&state.cn_font),
            font_size: 16,
            text: state.palette.text_untyped,
            background: state.palette.bg_color,
            ..Default::default()
        };
        label("选择难度：", vec2(x, y), &label_style);

        y = self.cefr_chks[self.cefr_chks.len() - 1].rect.y
            + self.cefr_chks[self.cefr_chks.len() - 1].rect.h
            + space;
        label("选择话题：", vec2(x, y), &label_style);

        let mut color = state.palette.main;
        color.a = 0.8;
        let chk_style = Style {
            font: Some(&state.cn_font),
            font_size: 20,
            text: state.palette.text_correct,
            background: state.palette.status_bg,
            hover: color,
            pressed: state.palette.text_untyped,
            border: BLACK,
            accent: state.palette.main,
            ..Default::default()
        };

        for chk in &self.cefr_chks {
            chk.draw(&chk_style);
        }

        for chk in &self.tag_chks {
            chk.draw(&chk_style);
        }
    }

    pub fn handle_cat2_input(&mut self, state: &mut State) -> Option<Action> {
        for chk in &mut self.cefr_chks {
            if chk.handle_input() {
                if chk.checked {
                    if !state.settings.cefrs.contains(&chk.value) {
                        state.settings.cefrs.push(chk.value);
                    }
                } else {
                    if state.settings.cefrs.len() > 1 {
                        state.settings.cefrs.retain(|&v| v != chk.value);
                    }
                }
                return None;
            }
        }

        for chk in &mut self.tag_chks {
            if chk.handle_input() {
                if chk.checked {
                    if !state.settings.tags.contains(&chk.value) {
                        state.settings.tags.push(chk.value);
                    }
                } else {
                    if state.settings.tags.len() > 1 {
                        state.settings.tags.retain(|&v| v != chk.value);
                    }
                }
                return None;
            }
        }
        None
    }
}
