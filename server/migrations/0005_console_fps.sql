-- Average FPS per console profile (Series S / Series X), shown as chips under the build's name in the ranking.
-- A JSON array of {"console": "series-s"|"series-x", "fps": number, "ours": bool, "note": string}: `ours` is our
-- own bench (reference laptop), otherwise another tester's benchmark on their PC. Descriptive, from builds.json
-- (`consoleFps`), kept current by seed::sync like the other build fields.
ALTER TABLE builds ADD COLUMN console_fps TEXT;
