# X creator feed

`server/src/news.rs` reads the latest posts from the creators' X accounts and serves them at `/api/news`, together with any posts an editor pinned (`news_pins` table). The home page shows them with `CreatorNews.svelte`: API posts first, otherwise pinned posts as X single-post embeds, otherwise plain follow cards.

> Read this when: the "From the creators / Latest on X" section is empty or wrong, you change handles, or you worry about X API cost.

## Key files

| Path | What it does |
|---|---|
| `server/src/news.rs` | `News` (`new`, `enabled`, `spawn`, `get`, `refresh`, `snapshot`), `Post`, `Account`, `Feed`. Constants `API = "https://api.x.com/2"`, `KEEP = 12`. |
| `server/src/main.rs` | Reads `X_BEARER_TOKEN`, `X_HANDLES`, `X_POLL_SECONDS`; spawns the loop when `TRACKER` is not `off`. |
| `server/src/api.rs` | `GET /api/news` (`news`: `News::snapshot()` plus a `pinned` list from `news_pins`), `POST /api/editor/news` (`pin_post`, `parse_post_url`), `DELETE /api/editor/news/{id}` (`unpin_post`). |
| `server/migrations/0002_news_pins.sql` | `news_pins (id TEXT PRIMARY KEY, handle, added_at)`. |
| `web/src/lib/components/app/CreatorNews.svelte` | Home-page section: native post cards, or pinned single-post embeds, or plain follow cards. |
| `web/src/lib/components/app/CreatorChip.svelte` | Avatar + `@handle` pill linking to `https://x.com/{handle}`. |
| `web/src/routes/+page.svelte` | Uses `CreatorChip` (small) in the "Created by" credit above the hero and `CreatorNews` near the bottom. |

## Configuration

| Variable | Default | Meaning |
|---|---|---|
| `X_BEARER_TOKEN` | unset | X API app bearer token. Unset = feature off (`enabled: false`). |
| `X_HANDLES` | `nathanRdev,tlafinas` | Comma-separated handles; spaces and a leading `@` are stripped. |
| `X_POLL_SECONDS` | 1800 | Interval between refreshes. |
| `TRACKER` | on | `off` also stops the news loop. |

These are not in `server/.env.example`. Pinning posts needs `EDITOR_TOKEN` instead.

## How the fetch works (`News::refresh`)

For each handle, in order:

1. If the account id is not cached: `GET {API}/users/by/username/{handle}?user.fields=profile_image_url,name`. Caches `id`, `name`, and avatar (`profile_image_url` with `_normal.` replaced by `_200x200.`).
2. `GET {API}/users/{id}/tweets?max_results=5&exclude=replies,retweets&tweet.fields=created_at,public_metrics`, plus `&since_id={since_id}` once a newest id is known.
3. If the response has no `data`, skip. Otherwise set `since_id = meta.newest_id` and add posts not already in the list.

Then sort all posts by `created_at` descending, keep the newest 12 (`KEEP`), set `last_ok`.

Auth is `Authorization: Bearer {token}`, `User-Agent: actiVIty-news`, 20 s timeout. Any non-2xx response aborts the whole refresh with `"X API {status} for {url}"` (logged as a warning); posts already kept stay.

### Storage

API posts are memory only (`Arc<RwLock<Feed>>`); only editor pins go into SQLite (`news_pins`). A restart forgets `since_id` and posts, so the first refresh after start re-reads up to 5 posts per handle.

### Cost

The X API bills per post returned. `README.md` gives about $0.005 per post. Per refresh this is at most 5 posts per handle, and usually 0 once `since_id` is set; at the 1800 s default that stays at cents a month. The user lookup is done once per handle per process.

## `GET /api/news`

```json
{ "enabled": true, "handles": ["nathanRdev", "tlafinas"], "lastFetchedAt": "2026-12-07T18:00:00.123+00:00",
  "posts": [ { "id": "...", "handle": "...", "name": "...", "avatarUrl": "...", "text": "...", "createdAt": "...",
               "url": "https://x.com/{handle}/status/{id}", "likes": 0, "reposts": 0, "replies": 0 } ],
  "pinned": [ { "id": "1234567890123456789", "handle": "nathanRdev", "url": "https://x.com/nathanRdev/status/1234567890123456789" } ] }
```

`pinned` is always present (read from SQLite on every request, so this handler can now return a 500 if the query fails). It is sorted newest first by comparing ids by length, then value (X ids grow over time), not by `added_at`.

## Pinned posts (editor API)

The fallback for when `X_BEARER_TOKEN` is not set. Pins live in SQLite and survive restarts.

| Call | Body | Effect |
|---|---|---|
| `POST /api/editor/news` | `{"url": "https://x.com/<handle>/status/<id>"}` | `parse_post_url` accepts `x.com` or `twitter.com` (optional `www.`/`mobile.`, optional scheme, trailing `?`/`#` ignored). Handle: 1-15 chars `[A-Za-z0-9_]`; id: 1-25 digits. Bad URL -> 400 "Paste a post link like ...". `INSERT OR IGNORE`, so re-pinning is a no-op. Returns `{id, handle}`. |
| `DELETE /api/editor/news/{id}` | none | Deletes the pin. Returns `{"removed": n}` (0 if it did not exist). |

Both need `Authorization: Bearer $EDITOR_TOKEN` (`check_editor`). Any handle is accepted, not only `X_HANDLES`.

```sh
curl -X POST https://your.host/api/editor/news \
  -H "Authorization: Bearer $EDITOR_TOKEN" -H "Content-Type: application/json" \
  -d '{"url":"https://x.com/nathanRdev/status/1234567890123456789"}'
```

## Front end

`CreatorNews.svelte` fetches `/api/news` on mount.

| State | Shown |
|---|---|
| Loading (`feed === null`) | Two pulsing placeholders |
| `native`: `enabled && posts.length > 0` | Up to 6 native cards (avatar, name, `@handle · ago`, text, replies/reposts/likes), each linking to the post. Pins are ignored. |
| Otherwise, if `pinned` is non-empty | Up to 6 pins (`slice(0, 6)`) in a two-column masonry (`.news-pins`, CSS columns). Each is a `<blockquote class="twitter-tweet">` with `CreatorChip` and a link; `https://platform.twitter.com/widgets.js` (id `x-widgets`) turns it into X's single-post embed, which works for logged-out visitors. Re-created on theme change (`mode.current`). Followed by "Follow @handle →" links. |
| Widgets fail (script error, or no `iframe` after 8 s) | `embedsFailed`: each blockquote stays as a chip plus "Read this post on X →" link. |
| Otherwise (feature off, no pins, or fetch failed) | One plain follow card per handle (an `<a>` to `https://x.com/{handle}`). |

X's profile-timeline embed (`twitter-timeline`) is no longer used: it shows nothing to visitors who are not signed in to X.

Handles come from the API response, or the hard-coded fallback `['nathanRdev', 'tlafinas']` if the request fails or returns none.

`CreatorChip.svelte` (`handle`, `small`) loads the avatar from `https://unavatar.io/x/{handle}?fallback=false` and shows the first letter if it fails. It does not use the API. The home-page "Created by" credit hard-codes `['tlafinas', 'nathanRdev']`.

## How to change

- **Different accounts:** set `X_HANDLES`. Also update the fallback list in `CreatorNews.svelte` and the credit list in `web/src/routes/+page.svelte` if they should match.
- **More posts:** raise `KEEP` in `news.rs` and the `slice(0, 6)` in `CreatorNews.svelte`. Raising `max_results` raises cost.
- **Persist API posts across restarts:** would need a table and a migration; today only pins are stored.
- **Show specific posts without the X API:** pin them with `POST /api/editor/news` (see above).

## Gotchas / known inconsistencies

- One failing handle (e.g. a renamed account returning an error) aborts the refresh for the handles after it in that cycle.
- If the user lookup returns no `data`, the id is cached as an empty string and every later timeline call for that handle fails until restart.
- `lastFetchedAt` is RFC 3339 with sub-second precision and `+00:00`, unlike the `Z` format used elsewhere.
- Pins accept any handle and are not checked against `X_HANDLES` or X itself; a deleted post just renders as a link.
- Pin order follows post id, not pin time, so an old post pinned today appears below newer ones.
- Post `text` is shown as plain text (`whitespace-pre-line`); links and entities are not expanded.

## Related

- [README.md](README.md), [discord-banner.md](discord-banner.md)
- [../backend/config.md](../backend/config.md), [../backend/api.md](../backend/api.md)
- [../frontend/components.md](../frontend/components.md)
