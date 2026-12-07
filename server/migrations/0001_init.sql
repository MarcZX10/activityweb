-- actiVIty schema. Everything that changes over time is append-only so history is never lost.

CREATE TABLE builds (
    id              TEXT PRIMARY KEY,           -- stable slug, e.g. "larpcity"
    name            TEXT NOT NULL,
    author          TEXT NOT NULL,
    avatar_url      TEXT,
    vendors         TEXT NOT NULL,              -- JSON array: ["nvidia"], ["nvidia","amd"]
    os              TEXT NOT NULL,              -- windows | linux
    repo_url        TEXT,                       -- NULL when the source is private
    releases_url    TEXT,
    repo_host       TEXT,                       -- github.com, git.gtahub.st, discord.gg ...
    summary         TEXT NOT NULL DEFAULT '',
    details         TEXT NOT NULL DEFAULT '',
    pros            TEXT NOT NULL DEFAULT '[]', -- JSON array of strings
    cons            TEXT NOT NULL DEFAULT '[]',
    low_end_score   INTEGER,                    -- BuildWatch's hand-ranked low-end list
    low_end_rank    INTEGER,
    origin          TEXT NOT NULL DEFAULT 'buildwatch-import',
    created_at      TEXT NOT NULL,
    updated_at      TEXT NOT NULL,              -- last time the build's own data changed
    removed_at      TEXT,                       -- builds are never deleted, only retired
    removed_note    TEXT
);

-- Every change to a build's reported state. The newest row is the current state.
CREATE TABLE snapshots (
    id              INTEGER PRIMARY KEY AUTOINCREMENT,
    build_id        TEXT NOT NULL REFERENCES builds(id),
    recorded_at     TEXT NOT NULL,
    source          TEXT NOT NULL,              -- buildwatch-import | editor | benchmark
    source_ref      TEXT,                       -- e.g. websiteport commit sha
    editor          TEXT,                       -- who made the change (editor API)
    reason          TEXT,                       -- why it changed
    reported_score  INTEGER,                    -- the hand-typed BuildWatch score, kept for reference
    status          TEXT NOT NULL,              -- Playable | In-Game | Boots | Menus | Not Booting | Private
    verified        INTEGER NOT NULL,           -- 1 = tested by the lab, 0 = estimated
    fps             REAL,                       -- NULL = not measured
    stability       REAL,
    graphics        REAL,
    story           REAL
);
CREATE INDEX snapshots_build ON snapshots(build_id, recorded_at);

-- One benchmark schema for every build. Raw shape kept in `detail`.
CREATE TABLE benchmarks (
    id              INTEGER PRIMARY KEY AUTOINCREMENT,
    build_id        TEXT NOT NULL REFERENCES builds(id),
    recorded_at     TEXT NOT NULL,
    source          TEXT NOT NULL,              -- lab | developer | community
    title           TEXT,
    verdict         TEXT,
    gpu             TEXT,
    cpu             TEXT,
    ram             TEXT,
    resolution      TEXT,
    upscaling       TEXT,
    frame_gen       TEXT,
    ray_tracing     TEXT,
    console_profile TEXT,
    target_fps      REAL,
    avg_fps         REAL,
    median_fps      REAL,
    low1_fps        REAL,
    low01_fps       REAL,
    min_fps         REAL,
    max_fps         REAL,
    total_frames    INTEGER,
    median_ms       REAL,
    p90_ms          REAL,
    p95_ms          REAL,
    p99_ms          REAL,
    over50_ms       INTEGER,
    over100_ms      INTEGER,
    longest_ms      REAL,
    duration        TEXT,
    note            TEXT,
    detail          TEXT NOT NULL DEFAULT '{}'  -- JSON: bars, vramGrowth, memory tables, footers
);
CREATE INDEX benchmarks_build ON benchmarks(build_id, recorded_at);

CREATE TABLE images (
    build_id        TEXT NOT NULL REFERENCES builds(id),
    position        INTEGER NOT NULL,
    url             TEXT NOT NULL,
    caption         TEXT,
    PRIMARY KEY (build_id, position)
);

-- Source repositories the tracker watches. One build has at most one repo.
CREATE TABLE repos (
    key             TEXT PRIMARY KEY,           -- "github.com/owner/name"
    build_id        TEXT REFERENCES builds(id),
    host            TEXT NOT NULL,
    kind            TEXT NOT NULL,              -- github | gitea | untracked
    owner           TEXT NOT NULL,
    name            TEXT NOT NULL,
    web_url         TEXT NOT NULL,
    untracked_reason TEXT,
    last_checked_at TEXT,
    last_ok_at      TEXT,
    last_error      TEXT,
    unavailable_status INTEGER                  -- 404 / 451 when the repo went away
);

-- Point-in-time repo numbers, one row per check that saw a change.
CREATE TABLE repo_stats (
    repo_key        TEXT NOT NULL REFERENCES repos(key),
    observed_at     TEXT NOT NULL,
    stars           INTEGER,
    forks           INTEGER,
    open_issues     INTEGER,
    watchers        INTEGER,
    size_kb         INTEGER,
    default_branch  TEXT,
    pushed_at       TEXT,
    PRIMARY KEY (repo_key, observed_at)
);

CREATE TABLE events (
    id              TEXT PRIMARY KEY,           -- stable per source: "github.com/o/r:commit:sha"
    repo_key        TEXT NOT NULL REFERENCES repos(key),
    kind            TEXT NOT NULL,              -- commit | release | tag | fork
    actor           TEXT,
    title           TEXT NOT NULL,
    body            TEXT,
    url             TEXT,
    created_at      TEXT NOT NULL,              -- when it happened at the source
    seen_at         TEXT NOT NULL,              -- when the tracker first saw it
    time_is_estimate INTEGER NOT NULL DEFAULT 0, -- 1 for lightweight tags (first-seen time)
    baseline        INTEGER NOT NULL DEFAULT 0  -- 1 = existed before tracking began (kept, not shown in the feed)
);
CREATE INDEX events_created ON events(created_at DESC);
CREATE INDEX events_repo ON events(repo_key, created_at DESC);

-- ETags per endpoint so unchanged pages cost nothing against the rate limit.
CREATE TABLE http_cache (
    url             TEXT PRIMARY KEY,
    etag            TEXT,
    updated_at      TEXT NOT NULL
);

CREATE TABLE tracker_runs (
    id              INTEGER PRIMARY KEY AUTOINCREMENT,
    started_at      TEXT NOT NULL,
    finished_at     TEXT,
    repos_checked   INTEGER NOT NULL DEFAULT 0,
    events_added    INTEGER NOT NULL DEFAULT 0,
    errors          TEXT NOT NULL DEFAULT '[]'
);

CREATE TABLE meta (
    key             TEXT PRIMARY KEY,
    value           TEXT NOT NULL
);
