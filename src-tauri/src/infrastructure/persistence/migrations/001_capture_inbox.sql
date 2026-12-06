CREATE TABLE active_draft (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    payload TEXT NOT NULL
);
CREATE TABLE captures (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    title TEXT NOT NULL,
    preview TEXT NOT NULL,
    image_count INTEGER NOT NULL CHECK(image_count BETWEEN 0 AND 9),
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
    payload TEXT NOT NULL
);
PRAGMA user_version = 1;
