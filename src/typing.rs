use crate::{db::*, state::*};
use macroquad::{
    audio::{PlaySoundParams, Sound, load_sound, play_sound},
    prelude::*,
};
use std::{
    collections::HashMap,
    time::{Duration, Instant},
};

#[derive(Debug, Clone)]
pub struct WordResult {
    pub id: Option<i64>,
    pub word: String,
    pub incorrect_count: usize,
}

impl WordResult {
    pub fn is_correct(&self) -> bool {
        self.incorrect_count == 0
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WpmSample {
    pub elapsed_ms: u64,
    pub wpm: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TypingAction {
    Input(char),
    Backspace,
    // Submit,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TypingEvent {
    pub elapsed_ms: u64,
    pub action: TypingAction,
}

#[derive(Debug, Clone)]
pub struct WordAttr {
    pub meaning: Option<String>,
    pub us_sound: Option<Sound>,
    pub id: Option<i64>,
}

#[derive(Debug, Clone)]
pub struct RoundInfo {
    pub chars: Vec<char>,
    pub typing_events: Vec<TypingEvent>,

    started_at: Option<Instant>,
    paused_at: Option<Instant>,
    paused_duration: Duration,
    duration_ms: Option<u64>,
    pub words_count: i64,
    pub correct_count: i64,
    pub incorrect_count: i64,

    pub word_attr_map: HashMap<String, WordAttr>,
}

impl RoundInfo {
    pub fn new() -> RoundInfo {
        Self {
            chars: Vec::new(),
            typing_events: Vec::new(),
            started_at: None,
            paused_at: None,
            paused_duration: Duration::ZERO,
            duration_ms: None,
            words_count: 0,
            correct_count: 0,
            incorrect_count: 0,
            word_attr_map: HashMap::new(),
        }
    }

    pub fn reset(&mut self) {
        self.chars.clear();
        self.typing_events.clear();
        self.started_at = None;
        self.paused_at = None;
        self.paused_duration = Duration::ZERO;
        self.duration_ms = None;
        self.words_count = 0;
        self.correct_count = 0;
        self.incorrect_count = 0;
        self.word_attr_map.clear();
    }

    pub fn again(&mut self) {
        self.typing_events.clear();
        self.started_at = None;
        self.paused_at = None;
        self.paused_duration = Duration::ZERO;
        self.duration_ms = None;
        self.words_count = 0;
        self.correct_count = 0;
        self.incorrect_count = 0;
    }

    pub fn is_started(&self) -> bool {
        self.started_at.is_some()
    }

    pub fn is_paused(&self) -> bool {
        self.paused_at.is_some()
    }

    pub fn is_finished(&self) -> bool {
        self.duration_ms.is_some()
    }

    pub fn pause(&mut self) {
        if self.is_paused() || self.is_finished() {
            return;
        }

        self.paused_at = Some(Instant::now());
    }

    pub fn resume(&mut self) {
        if self.is_finished() {
            return;
        }

        if let Some(paused_at) = self.paused_at.take() {
            if self.is_started() {
                self.paused_duration += paused_at.elapsed();
            }
        }
    }

    pub fn elapsed_ms(&self) -> u64 {
        if let Some(duration_ms) = self.duration_ms {
            return duration_ms;
        }

        let Some(started_at) = self.started_at else {
            return 0;
        };

        let now = self.paused_at.unwrap_or_else(Instant::now);

        now.duration_since(started_at)
            .saturating_sub(self.paused_duration)
            .as_millis() as u64
    }

    pub fn record(&mut self, action: TypingAction) -> bool {
        if self.is_paused() || self.is_finished() {
            return false;
        }

        self.started_at.get_or_insert_with(Instant::now);

        self.typing_events.push(TypingEvent {
            elapsed_ms: self.elapsed_ms(),
            action,
        });

        true
    }

    pub fn finish(&mut self) {
        self.duration_ms = Some(self.elapsed_ms());
        self.paused_at = None;
    }

    pub fn set_chars(&mut self, chars: Vec<char>) {
        self.chars = chars;
    }

    pub fn chars(&self) -> &[char] {
        &self.chars
    }

    pub fn stats(&self, state: &State) -> TypingRecord {
        let wpm = calc_wpm(self.correct_count, self.elapsed_ms()).round() as i64;
        let accuracy = calc_acc(self.correct_count, self.incorrect_count);

        let speed = (wpm as f32 / state.settings.target_wpm as f32).clamp(0.0, 1.0);
        let acc = (accuracy as f32 / 100.0).clamp(0.0, 1.0);
        let score = (100.0 * speed * acc.powi(2)).round() as i64;

        let duration = if let Some(ms) = self.duration_ms {
            (ms / 1000) as i64
        } else {
            0
        };

        TypingRecord {
            id: 0,
            mode: state.settings.mode,
            word_count: self.words_count,
            duration,
            wpm,
            raw_wpm: 0,
            accuracy,
            consistency: 0,
            correct_chars: self.correct_count,
            incorrect_chars: self.incorrect_count,
            score,
            missed_chars: 0,
            completed: true,
            created_at: unix_epoch() as i64,
        }
    }

    pub fn wpm_samples(&self) -> Vec<WpmSample> {
        const INTERVAL_MS: u64 = 1000;

        let duration_ms = self.elapsed_ms();

        if duration_ms == 0 {
            return Vec::new();
        }

        let mut samples = Vec::new();
        let mut correct_chars = 0usize;
        let mut event_index = 0usize;
        let mut elapsed_ms = INTERVAL_MS.min(duration_ms);

        loop {
            while let Some(event) = self.typing_events.get(event_index) {
                if event.elapsed_ms > elapsed_ms {
                    break;
                }

                match event.action {
                    TypingAction::Input(c) => {
                        if self.chars.get(correct_chars) == Some(&c) {
                            correct_chars += 1;
                        }
                    }

                    TypingAction::Backspace => {
                        // 当前 TypingScene 不支持退格
                    }
                }

                event_index += 1;
            }

            let wpm = calc_wpm(correct_chars as i64, elapsed_ms);

            samples.push(WpmSample { elapsed_ms, wpm });

            if elapsed_ms == duration_ms {
                break;
            }

            elapsed_ms = (elapsed_ms + INTERVAL_MS).min(duration_ms);
        }

        samples
    }

    pub fn word_results(&self) -> Vec<WordResult> {
        let mut results = Vec::new();
        let mut errors = vec![0usize; self.chars.len()];
        let mut char_index = 0usize;

        // 1. 回放打字动作，统计每个字符位置的错误次数
        for event in &self.typing_events {
            match event.action {
                TypingAction::Input(c) => {
                    let Some(&expected) = self.chars.get(char_index) else {
                        break;
                    };

                    if c == expected {
                        char_index += 1;
                    } else {
                        errors[char_index] += 1;
                    }
                }

                TypingAction::Backspace => {
                    // 当前打字模式不支持退格
                }
            }
        }

        // 2. 按单词汇总错误次数
        let mut start = 0;

        while start < char_index {
            // 跳过空白字符
            if self.chars[start].is_whitespace() {
                start += 1;
                continue;
            }

            // 寻找单词结束位置
            let mut end = start + 1;

            while end < self.chars.len() && !self.chars[end].is_whitespace() {
                end += 1;
            }

            // 尚未完成的单词不参与统计
            if end > char_index {
                break;
            }

            let word = self.chars[start..end].iter().collect::<String>();

            let incorrect_count = errors[start..end].iter().sum();

            let id = self.word_attr_map.get(&word).and_then(|attr| attr.id);
            results.push(WordResult {
                word,
                incorrect_count,
                id,
            });

            start = end;
        }

        results
    }
}

pub fn calc_wpm(correct_count: i64, elapsed_ms: u64) -> f64 {
    if elapsed_ms == 0 {
        return 0.0;
    }

    correct_count as f64 * 12_000.0 / elapsed_ms as f64
}

pub fn calc_acc(correct_count: i64, incorrect_count: i64) -> i64 {
    let count = correct_count + incorrect_count;
    if count > 0 {
        correct_count * 100 / count
    } else {
        0
    }
}

pub async fn pick_words(state: &State) -> (Vec<String>, HashMap<String, WordAttr>) {
    let mut word_attr_map: HashMap<String, WordAttr> = HashMap::new();
    let mut texts: Vec<String> = Vec::new();

    let words = if state.settings.mode == REPEAT_MODE_VALUE {
        pick_repeat_mode_words(state)
    } else if state.settings.mode == SCORE_MODE_VALUE {
        pick_normal_mode_words(state)
    } else {
        // normal mode
        pick_normal_mode_words(state)
    };

    let Some(words) = words else {
        return (texts, word_attr_map);
    };

    for word in words {
        let mut meaning = String::new();
        if let Some(uk) = &word.phonetic_uk {
            meaning.push_str("英");
            meaning.push_str(&uk);
            meaning.push_str(" ");
        }

        if let Some(us) = &word.phonetic_us {
            meaning.push_str("美");
            meaning.push_str(&us);
            meaning.push_str("\n");
        }
        meaning.push_str(&word.meaning);
        let us_sound = match word_attr_map.get(&word.word) {
            Some(attr) if attr.us_sound.is_some() => None,
            _ => load_words_sound(&word.word).await,
        };
        // let us_sound = if let Some(attr) = word_attr_map.get(&word.word) {
        //     if attr.us_sound.is_none() {
        //         load_words_sound(&word.word).await
        //     } else {
        //         None
        //     }
        // } else {
        //     load_words_sound(&word.word).await
        // };
        texts.push(word.word.clone());
        word_attr_map.insert(
            word.word,
            WordAttr {
                meaning: Some(meaning),
                id: Some(word.id),
                us_sound: us_sound,
            },
        );
    }

    (texts, word_attr_map)
}

pub fn pick_normal_mode_words(state: &State) -> Option<Vec<Word>> {
    let limit = state.settings.words_count_per_round as i64;
    if limit <= 0 {
        return None;
    }
    let count = if limit == 1 {
        1
    } else {
        limit * 5_i64 / 10_i64
    };
    let old_words =
        state
            .db
            .get_incorrect_words(&state.settings.cefrs, &state.settings.tags, count);
    let (count, old_words) = match old_words {
        Ok(w) => (w.len() as i64, w),
        Err(_) => (0_i64, Vec::new()),
    };
    let limit = limit - count;
    let words = state
        .db
        .list_by_cefr_tag(&state.settings.cefrs, &state.settings.tags, limit);
    println!("new: {} old: {}", limit, count);

    if let Ok(mut words) = words {
        words.extend(old_words);
        Some(words)
    } else {
        None
    }
}

pub fn pick_repeat_mode_words(state: &State) -> Option<Vec<Word>> {
    let words = state
        .db
        .get_incorrect_words(&state.settings.cefrs, &state.settings.tags, 1)
        .ok();

    let result = get_first_word(state, words);

    let result = result.or_else(|| {
        let words = state
            .db
            .list_by_cefr_tag(&state.settings.cefrs, &state.settings.tags, 1)
            .ok();
        get_first_word(state, words)
    });

    result
}

pub fn pick_score_mode_words() -> Vec<Word> {
    todo!()
}

fn get_first_word(state: &State, words: Option<Vec<Word>>) -> Option<Vec<Word>> {
    let result = if let Some(words) = words {
        if let Some(ws) = words.first() {
            Some(vec![ws.clone(); state.settings.words_count_per_round])
        } else {
            None
        }
    } else {
        None
    };

    result
}

async fn load_words_sound(word: impl AsRef<str>) -> Option<Sound> {
    let word = word.as_ref();

    let us_path = format!("audio/us/{word}.ogg");
    // let uk_path = format!("assets/audio/uk/{word}.ogg");

    if let Ok(us) = load_sound(&us_path).await {
        Some(us)
    } else {
        None
    }
}

//// TODO: 下面4个方法移到typing widget
pub fn cursor_alpha(elapsed: f64, duration: f64) -> f32 {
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

pub fn split_word(chars: &[char], index: usize) -> Option<String> {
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

pub fn play_hit_sound(sound: &Sound) {
    play_sound(
        sound,
        PlaySoundParams {
            looped: false,
            volume: 1.0,
        },
    );
}

pub fn speak_word(state: &State, round_info: &RoundInfo, current_word: impl AsRef<str>) {
    if !state.settings.is_reading {
        return;
    }

    let sound = round_info
        .word_attr_map
        .get(current_word.as_ref())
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
