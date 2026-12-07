-- Creator posts pinned by an editor, shown with X's single-post embed when the X API is off.
CREATE TABLE IF NOT EXISTS news_pins (
    id TEXT PRIMARY KEY,          -- the post's id (from its x.com/<handle>/status/<id> URL)
    handle TEXT NOT NULL,
    added_at TEXT NOT NULL
);
