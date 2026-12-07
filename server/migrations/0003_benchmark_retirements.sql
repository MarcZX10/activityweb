-- Benchmarks that no longer describe their build, e.g. dropped from builds.json after a newer
-- run without a frame-time log. Append-only: the benchmark row is kept as history; a row here
-- only says it stopped counting. Retired benchmarks are left out of scores and build pages.
CREATE TABLE IF NOT EXISTS benchmark_retirements (
    benchmark_id INTEGER PRIMARY KEY REFERENCES benchmarks(id),
    retired_at TEXT NOT NULL,
    reason TEXT NOT NULL
);
