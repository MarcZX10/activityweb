-- The internal render size a build uses by default when it is not the game's own (e.g. "540p": the CNF
-- upscaler family renders 960x544 under a 1080p output). Shown on the site as a graphics penalty note.
-- Descriptive, from builds.json (`renderRes`), kept current by seed::sync like the other build fields.
ALTER TABLE builds ADD COLUMN render_res TEXT;
