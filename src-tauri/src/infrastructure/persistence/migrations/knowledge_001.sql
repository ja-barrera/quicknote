CREATE TABLE index_state (id INTEGER PRIMARY KEY CHECK(id=1), root TEXT NOT NULL, indexed_at TEXT NOT NULL, skipped INTEGER NOT NULL);
CREATE VIRTUAL TABLE notes USING fts5(path, title, body, hash UNINDEXED, tokenize='unicode61 remove_diacritics 2');
PRAGMA user_version=1;
