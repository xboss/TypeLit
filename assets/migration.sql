BEGIN TRANSACTION;
CREATE TABLE IF NOT EXISTS "settings" (
	"id"	INTEGER NOT NULL,
	"name"	TEXT NOT NULL,
	"value"	TEXT NOT NULL,
	"updated_at"	INTEGER NOT NULL DEFAULT (unixepoch()),
	PRIMARY KEY("id" AUTOINCREMENT)
);
CREATE TABLE IF NOT EXISTS "typing_records" (
	"id"	INTEGER NOT NULL,
	"mode"	INTEGER NOT NULL DEFAULT 0,
	"word_count"	INTEGER NOT NULL DEFAULT 0,
	"duration"	INTEGER NOT NULL DEFAULT 0,
	"wpm"	INTEGER NOT NULL DEFAULT 0,
	"raw_wpm"	INTEGER NOT NULL DEFAULT 0,
	"accuracy"	INTEGER NOT NULL DEFAULT 0,
	"consistency"	INTEGER NOT NULL DEFAULT 0,
	"correct_chars"	INTEGER NOT NULL DEFAULT 0,
	"incorrect_chars"	INTEGER NOT NULL DEFAULT 0,
	"score"	INTEGER NOT NULL DEFAULT 0,
	"missed_chars"	INTEGER NOT NULL DEFAULT 0,
	"completed"	INTEGER NOT NULL DEFAULT 1,
	"created_at"	INTEGER NOT NULL DEFAULT (unixepoch()),
	PRIMARY KEY("id" AUTOINCREMENT)
);
CREATE TABLE IF NOT EXISTS "word_stats" (
	"id"	INTEGER NOT NULL,
	"word_id"	INTEGER NOT NULL UNIQUE,
	"appear_count"	INTEGER NOT NULL DEFAULT 0,
	"incorrect_count"	INTEGER NOT NULL DEFAULT 0,
	"correct_count"	INTEGER NOT NULL DEFAULT 0,
	"familiarity"	REAL NOT NULL DEFAULT 0,
	"last_seen_at"	INTEGER,
	"last_error_at"	INTEGER,
	"updated_at"	INTEGER NOT NULL DEFAULT (unixepoch()),
	PRIMARY KEY("id" AUTOINCREMENT)
);
CREATE TABLE IF NOT EXISTS "words" (
	"id"	INTEGER NOT NULL,
	"word"	TEXT NOT NULL,
	"meaning"	TEXT NOT NULL,
	"phonetic_us"	TEXT,
	"phonetic_uk"	TEXT,
	"tag"	TEXT,
	"cefr"	TEXT,
	PRIMARY KEY("id" AUTOINCREMENT)
);
CREATE UNIQUE INDEX IF NOT EXISTS "ux_words_normalized_word" ON "words" (
	lower(trim("word"))
);
COMMIT;
