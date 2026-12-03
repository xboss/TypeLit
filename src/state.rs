use macroquad::audio::{Sound, load_sound};
use macroquad::prelude::*;
use serde::{Deserialize, Serialize};

use directories::ProjectDirs;
use std::{
    env, fs, io,
    path::PathBuf,
    time::{SystemTime, UNIX_EPOCH},
};

use crate::{db::*, typing::*};

///////////////////////////////////////////

pub struct Palette {
    pub bg_color: Color,
    pub text_untyped: Color,
    pub text_correct: Color,
    pub text_incorrect: Color,
    pub main: Color,
    pub status_bg: Color,
}

impl Palette {
    pub fn new() -> Self {
        Self {
            bg_color: Color::from_hex(0x323437), //new(0.19, 0.20, 0.21, 1.00), // #323437
            text_untyped: Color::new(0.39, 0.40, 0.41, 1.00), // #646669
            text_correct: Color::new(0.82, 0.82, 0.77, 1.00), // #d1d0c5
            text_incorrect: Color::new(0.79, 0.28, 0.33, 1.00), // #ca4754
            main: Color::new(0.89, 0.72, 0.08, 1.00), // #e2b714
            status_bg: Color::new(0.17, 0.18, 0.19, 1.00), // #2C2E31
        }
    }
}

///////////////////////////////////////////

pub const NORMAL_MODE_VALUE: i64 = 1;
pub const REPEAT_MODE_VALUE: i64 = 2;
pub const SCORE_MODE_VALUE: i64 = 3;

// settings
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Settings {
    pub mode: i64,
    pub target_wpm: usize,
    pub cefrs: Vec<CEFR>,
    pub tags: Vec<TAG>,
    pub words_count_per_round: usize,
    pub is_typing_sound: bool,
    pub is_reading: bool,
    pub is_meaning: bool,
    pub is_fps_locking: bool,
}

impl Default for Settings {
    fn default() -> Self {
        let cefrs = vec![CEFR::A1].to_vec();
        let tags = vec![TAG::DAILY].to_vec();
        Self {
            mode: NORMAL_MODE_VALUE,
            target_wpm: 50,
            cefrs,
            tags,
            words_count_per_round: 5,
            is_typing_sound: true,
            is_reading: true,
            is_meaning: true,
            is_fps_locking: true,
        }
    }
}

///////////////////////////////////////////

pub struct State {
    pub palette: Palette,
    pub en_font: Font,
    pub cn_font: Font,
    pub type_sound: Sound,
    pub miss_sound: Sound,
    pub db: Db,
    pub settings: Settings,
}

impl State {
    pub async fn new() -> Self {
        let assets = assets_dir().expect("Cannot locate assets directory");
        set_pc_assets_folder(assets.to_str().expect("Invalid assets path"));

        let mut file = "RobotoMono-Regular.ttf";
        let en_font = load_ttf_font(file)
            .await
            .expect(&format!("load {} error.", file));

        file = "MiSans-Medium.ttf";
        let cn_font = load_ttf_font(file)
            .await
            .expect(&format!("load {} error.", file));

        file = "type.wav";
        let type_sound = load_sound(file)
            .await
            .expect(&format!("load {} error.", file));
        file = "miss.wav";
        let miss_sound = load_sound(file)
            .await
            .expect(&format!("load {} error.", file));

        let db = Db::new();
        let settings = db
            .get_settings()
            .ok()
            .flatten()
            .and_then(|sets| serde_json::from_str(&sets.value).ok())
            .unwrap_or(Settings::default());

        Self {
            palette: Palette::new(),
            en_font,
            cn_font,
            type_sound,
            miss_sound,
            db,
            settings,
        }
    }
}

///////////////////////////////////////////
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsOrigin {
    Index,
    Typing,
}
#[derive(Debug, Clone)]
pub enum Action {
    Index,
    StartTyping,
    RestartTyping,
    ContinueTyping,
    ShowResult(RoundInfo),
    ShowSettings(SettingsOrigin),
    Replay(RoundInfo),
    Exit,
}

///////////////////////////////////////////
/*
Common European Framework of Reference for Languages:

等级	能力水平	大致描述
A1	入门级（Beginner）	掌握最基本的词汇和日常表达
A2	初级（Elementary）	能进行简单的日常交流
B1	中级（Intermediate）	能处理旅行、工作等常见场景
B2	中高级（Upper Intermediate）	能理解较复杂的内容，较流利地交流
C1	高级（Advanced）	能灵活、准确地使用语言
C2	精通级（Proficiency）	能理解和表达几乎所有类型的语言内容
 */
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum CEFR {
    ALL,
    A1,
    A2,
    B1,
    B2,
    C1,
    C2,
}

impl CEFR {
    pub fn key(self) -> &'static str {
        match self {
            CEFR::ALL => "all",
            CEFR::A1 => "A1",
            CEFR::A2 => "A2",
            CEFR::B1 => "B1",
            CEFR::B2 => "B2",
            CEFR::C1 => "C1",
            CEFR::C2 => "C2",
        }
    }

    pub fn value(self) -> &'static str {
        match self {
            CEFR::ALL => "全部",
            CEFR::A1 => "入门",
            CEFR::A2 => "初级",
            CEFR::B1 => "中级",
            CEFR::B2 => "中高级",
            CEFR::C1 => "高级",
            CEFR::C2 => "精通",
        }
    }
}

/*
TAGS:

arts 艺术
city 城市
daily 生活
economy 经济
education 教育
emotion 情感
environment 环境
government 政法
health 健康
history 历史
media 媒体
nature 自然
science 科学
society 社会
sport 运动
technology 科技
thinking 思维
travel 旅行
work 职场
 */

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum TAG {
    ALL,
    ARTS,
    CITY,
    DAILY,
    ECONOMY,
    EDUCATION,
    EMOTION,
    ENVIRONMENT,
    GOVERNMENT,
    HEALTH,
    HISTORY,
    MEDIA,
    NATURE,
    SCIENCE,
    SOCIETY,
    SPORT,
    TECHNOLOGY,
    THINKING,
    TRAVEL,
    WORK,
}

impl TAG {
    pub fn key(self) -> &'static str {
        match self {
            TAG::ALL => "all",
            TAG::ARTS => "arts",
            TAG::CITY => "city",
            TAG::DAILY => "daily",
            TAG::ECONOMY => "economy",
            TAG::EDUCATION => "education",
            TAG::EMOTION => "emotion",
            TAG::ENVIRONMENT => "environment",
            TAG::GOVERNMENT => "government",
            TAG::HEALTH => "health",
            TAG::HISTORY => "history",
            TAG::MEDIA => "media",
            TAG::NATURE => "nature",
            TAG::SCIENCE => "science",
            TAG::SOCIETY => "society",
            TAG::SPORT => "sport",
            TAG::TECHNOLOGY => "technology",
            TAG::THINKING => "thinking",
            TAG::TRAVEL => "travel",
            TAG::WORK => "work",
        }
    }

    pub fn value(self) -> &'static str {
        match self {
            TAG::ALL => "全部",
            TAG::ARTS => "艺术",
            TAG::CITY => "城市",
            TAG::DAILY => "生活",
            TAG::ECONOMY => "经济",
            TAG::EDUCATION => "教育",
            TAG::EMOTION => "情感",
            TAG::ENVIRONMENT => "环境",
            TAG::GOVERNMENT => "政法",
            TAG::HEALTH => "健康",
            TAG::HISTORY => "历史",
            TAG::MEDIA => "媒体",
            TAG::NATURE => "自然",
            TAG::SCIENCE => "科学",
            TAG::SOCIETY => "社会",
            TAG::SPORT => "运动",
            TAG::TECHNOLOGY => "科技",
            TAG::THINKING => "思维",
            TAG::TRAVEL => "旅行",
            TAG::WORK => "职场",
        }
    }
}

///////////////////////////////////////////

pub fn unix_epoch() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("The system time is earlier than the UNIX_EPOCH")
        .as_secs()
}

pub fn assets_dir() -> io::Result<PathBuf> {
    let exe = env::current_exe()?;

    let exe_dir = exe
        .parent()
        .ok_or_else(|| io::Error::other("Cannot locate executable directory"))?;

    // macOS App Bundle
    #[cfg(target_os = "macos")]
    {
        if let Some(contents) = exe_dir.parent() {
            let path = contents.join("Resources").join("assets");

            if path.is_dir() {
                return Ok(path);
            }
        }
    }

    // Windows / Linux / standalone binary
    let path = exe_dir.join("assets");

    if path.is_dir() {
        return Ok(path);
    }

    // Development environment
    let path = env::current_dir()?.join("assets");

    if path.is_dir() {
        return Ok(path);
    }

    Err(io::Error::new(
        io::ErrorKind::NotFound,
        "Assets directory not found",
    ))
}

pub fn data_dir() -> io::Result<PathBuf> {
    let dirs = ProjectDirs::from("com", "xboss", "TypeLit")
        .ok_or_else(|| io::Error::other("Cannot locate data directory"))?;

    let path = dirs.data_dir();

    fs::create_dir_all(path)?;

    Ok(path.to_path_buf())
}

pub fn database_path() -> io::Result<PathBuf> {
    let target = data_dir()?.join("typelit.db");

    if !target.exists() {
        let source = assets_dir()?.join("typelit.db");
        fs::copy(source, &target)?;
    }

    Ok(target)
}
