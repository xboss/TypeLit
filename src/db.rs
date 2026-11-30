use crate::state::*;
use rusqlite::{
    Connection, OpenFlags, OptionalExtension, Result, Row, params, params_from_iter, types::Value,
};
use std::time::Duration;

pub struct Db {
    conn: Connection,
}

impl Db {
    pub fn new() -> Self {
        let file = database_path().expect("invalid database path."); //"assets/typelit.db";
        println!("database path: {:?}", file);
        let conn = Connection::open_with_flags(&file, OpenFlags::SQLITE_OPEN_READ_WRITE)
            .expect(&format!("load {:?} error.", file));
        let _ = conn.busy_timeout(Duration::from_secs(3));
        Self { conn }
    }

    pub fn list_by_cefr_tag(&self, cefrs: &[CEFR], tags: &[TAG], limit: i64) -> Result<Vec<Word>> {
        println!("cefrs: {:?} tags: {:?} limit: {}", cefrs, tags, limit);
        let mut sql = String::from(
            "
SELECT id, word, meaning, phonetic_us, phonetic_uk, tag, cefr FROM words WHERE 1 = 1 AND word NOT LIKE '% %' ",
        );

        let mut params: Vec<Value> = Vec::new();

        // CEFR
        if !cefrs.is_empty() {
            let placeholder = vec!["?"; cefrs.len()].join(",");
            sql.push_str(&format!(" AND cefr IN ({placeholder})"));
            for cefr in cefrs {
                params.push(Value::Text(cefr.key().to_string()));
            }
        }

        // TAG
        if !tags.is_empty() {
            let placeholder = vec!["?"; tags.len()].join(",");
            sql.push_str(&format!(" AND tag IN ({placeholder})"));

            for tag in tags {
                params.push(Value::Text(tag.key().to_string()))
            }
        }

        sql.push_str(" ORDER BY RANDOM() LIMIT ?");
        params.push(Value::Integer(limit.max(0)));

        println!("sql: {} params: {:?}", sql, params);
        let mut stmt = self.conn.prepare(&sql)?;
        let rows = stmt.query_map(params_from_iter(params.iter()), Self::map_word)?;

        rows.collect()

        //     let mut stmt = self
        //         .conn
        //         .prepare_cached("select id, word, meaning, phonetic_us, phonetic_uk, tag, cefr from words where cefr = ?1 and tag = ?2 order by RANDOM() limit ?3")?;

        //     let rows = stmt.query_map(params![cefr.key(), tag.key(), limit.max(0)], Self::map_word)?;

        //     rows.collect()
    }

    fn map_word(row: &Row) -> Result<Word> {
        Ok(Word {
            id: row.get(0)?,
            word: row.get(1)?,
            meaning: row.get(2)?,
            phonetic_us: row.get(3)?,
            phonetic_uk: row.get(4)?,
            tag: row.get(5)?,
            cefr: row.get(6)?,
        })
    }

    pub fn insert_typing_record(&self, record: &TypingRecord) -> Result<i64> {
        self.conn
            .execute("insert into typing_records (
mode, word_count, duration, wpm, raw_wpm, accuracy, consistency, correct_chars, incorrect_chars, score, missed_chars, completed
) values (
?1, ?2, ?3, ?4, ?5, ?6,?7, ?8, ?9, ?10, ?11, ?12
)", params![
    record.mode,
    record.word_count,
    record.duration,
    record.wpm,
    record.raw_wpm,
    record.accuracy,
    record.consistency,
    record.correct_chars,
    record.incorrect_chars,
    record.score,
    record.missed_chars,
    record.completed,
])?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn get_top_wpm(&self) -> Result<Option<TypingRecord>> {
        self.conn
            .query_row(
                "
SELECT
    id,
    mode,
    word_count,
    duration,
    wpm,
    raw_wpm,
    accuracy,
    consistency,
    correct_chars,
    incorrect_chars,
    score,
    missed_chars,
    completed,
    created_at
FROM typing_records
ORDER BY wpm DESC
LIMIT 1
",
                params![],
                Self::map_typing_record,
            )
            .optional()
    }

    pub fn get_top_acc(&self) -> Result<Option<TypingRecord>> {
        self.conn
            .query_row(
                "
SELECT
    id,
    mode,
    word_count,
    duration,
    wpm,
    raw_wpm,
    accuracy,
    consistency,
    correct_chars,
    incorrect_chars,
    score,
    missed_chars,
    completed,
    created_at
FROM typing_records
ORDER BY accuracy DESC
LIMIT 1
",
                params![],
                Self::map_typing_record,
            )
            .optional()
    }

    pub fn get_last_record(&self) -> Result<Option<TypingRecord>> {
        self.conn
            .query_row(
                "
SELECT
    id,
    mode,
    word_count,
    duration,
    wpm,
    raw_wpm,
    accuracy,
    consistency,
    correct_chars,
    incorrect_chars,
    score,
    missed_chars,
    completed,
    created_at
FROM typing_records
ORDER BY created_at DESC
LIMIT 1
",
                params![],
                Self::map_typing_record,
            )
            .optional()
    }

    fn map_typing_record(row: &Row) -> Result<TypingRecord> {
        Ok(TypingRecord {
            id: row.get(0)?,
            mode: row.get(1)?,
            word_count: row.get(2)?,
            duration: row.get(3)?,
            wpm: row.get(4)?,
            raw_wpm: row.get(5)?,
            accuracy: row.get(6)?,
            consistency: row.get(7)?,
            correct_chars: row.get(8)?,
            incorrect_chars: row.get(9)?,
            score: row.get(10)?,
            missed_chars: row.get(11)?,
            completed: row.get(12)?,
            created_at: row.get(13)?,
        })
    }

    pub fn insert_word_stat(&self, word_stat: &WordStat) -> Result<i64> {
        self.conn.execute(
            "
insert into word_stats (word_id,appear_count,incorrect_count,correct_count,familiarity,last_seen_at,last_error_at
) values (?1, ?2, ?3, ?4, ?5, ?6, ?7)
",
            params![
                word_stat.word_id,
                word_stat.appear_count,
                word_stat.incorrect_count,
                word_stat.correct_count,
                word_stat.familiarity,
                word_stat.last_seen_at,
                word_stat.last_error_at
            ],
        )?;

        Ok(self.conn.last_insert_rowid())
    }

    pub fn get_word_stat_by_word_id(&self, word_id: i64) -> Result<Option<WordStat>> {
        self.conn
            .query_row(
                "select id,word_id,appear_count,incorrect_count,correct_count,familiarity,last_seen_at,last_error_at,updated_at
from word_stats
where word_id = ?1",
                params![word_id],
                Self::map_word_stat,
            )
            .optional()
    }

    pub fn get_incorrect_words(
        &self,
        cefrs: &[CEFR],
        tags: &[TAG],
        limit: i64,
    ) -> Result<Vec<Word>> {
        let mut sql = String::from("
SELECT w.id, w.word, w.meaning, w.phonetic_us, w.phonetic_uk, w.tag, w.cefr, (s.incorrect_count - s.correct_count) AS diff FROM word_stats s JOIN words w ON w.id = s.word_id WHERE s.incorrect_count - s.correct_count > 0
");

        let mut params: Vec<Value> = Vec::new();

        // cefr
        if !cefrs.is_empty() {
            let placeholder = vec!["?"; cefrs.len()].join(",");
            sql.push_str(&format!(" AND cefr IN ({placeholder})"));

            for cefr in cefrs {
                params.push(Value::Text(cefr.key().to_string()));
            }
        }

        // tag
        if !tags.is_empty() {
            let placeholder = vec!["?"; tags.len()].join(",");
            sql.push_str(&format!(" AND tag IN ({placeholder})"));

            for tag in tags {
                params.push(Value::Text(tag.key().to_string()));
            }
        }

        sql.push_str(" ORDER BY RANDOM() LIMIT ?");
        params.push(Value::Integer(limit.max(0)));

        let mut stmt = self.conn.prepare(&sql)?;
        let rows = stmt.query_map(params_from_iter(params.iter()), Self::map_word)?;

        rows.collect()

        //         let mut stmt = self.conn.prepare_cached(
        //             "SELECT w.id, w.word, w.meaning, w.phonetic_us, w.phonetic_uk, w.tag, w.cefr, (s.incorrect_count - s.correct_count) AS diff
        // FROM word_stats s
        // JOIN words w ON w.id = s.word_id
        // WHERE s.incorrect_count - s.correct_count > 0 AND w.cefr = ?1 AND w.tag = ?2
        // ORDER BY diff DESC
        // LIMIT ?3",
        //         )?;

        //         let rows = stmt.query_map(params![cefr.key(), tag.key(), limit.max(0)], Self::map_word)?;

        //         rows.collect()
    }

    pub fn update_word_stat(&self, word_id: i64, is_correct: bool) -> Result<bool> {
        let word_stat = self.get_word_stat_by_word_id(word_id)?;
        if let Some(mut ws) = word_stat {
            // update
            if is_correct {
                ws.correct_count += 1;
            } else {
                ws.incorrect_count += 1;
                ws.last_error_at = unix_epoch() as i64;
            }
            ws.appear_count += 1;
            ws.last_seen_at = unix_epoch() as i64;
            // TODO: calculate familiarity
            // let mut count = 0;
            let count = if is_correct {
                let sql = "update word_stats set incorrect_count = ?1, correct_count = ?2, appear_count = ?3, last_seen_at = unixepoch(), updated_at = unixepoch() where id = ?4";
                self.conn.execute(
                    sql,
                    params![ws.incorrect_count, ws.correct_count, ws.appear_count, ws.id],
                )?
            } else {
                let sql = "update word_stats set incorrect_count = ?1, correct_count = ?2, last_error_at = ?3, appear_count = ?4, last_seen_at = unixepoch(), updated_at = unixepoch() where id = ?5";
                self.conn.execute(
                    sql,
                    params![
                        ws.incorrect_count,
                        ws.correct_count,
                        ws.last_error_at,
                        ws.appear_count,
                        ws.id
                    ],
                )?
            };

            return Ok(count > 0);
        } else {
            // insert
            let (correct_count, incorrect_count) = if is_correct { (1, 0) } else { (0, 1) };
            let mut word_stat = WordStat::default();
            word_stat.word_id = word_id;
            word_stat.appear_count = 1;
            word_stat.incorrect_count = incorrect_count;
            word_stat.correct_count = correct_count;
            word_stat.last_seen_at = unix_epoch() as i64;
            if incorrect_count > 0 {
                word_stat.last_error_at = unix_epoch() as i64;
            }
            // TODO: calculate familiarity
            let id = self.insert_word_stat(&word_stat)?;
            println!("insert word stat id: {} {:?}", id, word_stat);
            return Ok(id > 0);
        };
    }

    fn map_word_stat(row: &Row) -> Result<WordStat> {
        Ok(WordStat {
            id: row.get(0)?,
            word_id: row.get(1)?,
            appear_count: row.get(2)?,
            incorrect_count: row.get(3)?,
            correct_count: row.get(4)?,
            familiarity: row.get(5)?,
            last_seen_at: row.get(6)?,
            last_error_at: row.get(7)?,
            updated_at: row.get(8)?,
        })
    }

    pub fn get_settings(&self) -> Result<Option<Settings>> {
        self.conn
            .query_row(
                "SELECT id, name, value, updated_at FROM settings where name = 'all' limit 1",
                params![],
                Self::map_settings,
            )
            .optional()
    }

    pub fn update_settings(&self, value: impl AsRef<str>) -> bool {
        if let Ok(Some(_)) = self.get_settings() {
            // update
            let sql = "UPDATE settings set value = ?1, updated_at = unixepoch() where name = 'all'";
            if let Ok(count) = self.conn.execute(sql, params![value.as_ref()]) {
                return count > 0;
            } else {
                println!("error update settings...");
            };
            return false;
        };

        // insert
        let sql = "INSERT INTO settings (name, value, updated_at) VALUES ('all', ?1, unixepoch())";
        if let Ok(count) = self.conn.execute(sql, params![value.as_ref()]) {
            return count > 0;
        };

        return false;
    }

    fn map_settings(row: &Row) -> Result<Settings> {
        Ok(Settings {
            id: row.get(0)?,
            name: row.get(1)?,
            value: row.get(2)?,
            updated_at: row.get(3)?,
        })
    }
}

#[derive(Debug, Clone, Default)]
pub struct Word {
    pub id: i64,
    pub word: String,
    pub meaning: String,
    pub phonetic_us: Option<String>,
    pub phonetic_uk: Option<String>,
    pub tag: Option<String>,
    pub cefr: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct TypingRecord {
    pub id: i64,
    pub mode: i64,
    pub word_count: i64,
    pub duration: i64,
    pub wpm: i64,
    pub raw_wpm: i64,
    pub accuracy: i64,
    pub consistency: i64,
    pub correct_chars: i64,
    pub incorrect_chars: i64,
    pub score: i64,
    pub missed_chars: i64,
    pub completed: bool,
    pub created_at: i64,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct WordStat {
    pub id: i64,
    pub word_id: i64,
    pub appear_count: i64,
    pub incorrect_count: i64,
    pub correct_count: i64,
    pub familiarity: f64,
    pub last_seen_at: i64,
    pub last_error_at: i64,
    pub updated_at: i64,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Settings {
    pub id: i64,
    pub name: String,
    pub value: String,
    pub updated_at: i64,
}
