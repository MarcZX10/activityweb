# X creator feed

`server/src/news.rs` reads the latest posts from the creators' X accounts and serves them at `/api/news`; the home page shows them with `CreatorNews.svelte`, or falls back to X's embedded timelines.

> Read this when: the "From the creators / Latest on X" section is empty or wrong, you change handles, or you worry about X API cost.

## Key files

| Path | What it does |
|---|---|
| `server/src/news.rs` | `News` (`new`, `enabled`, `spawn`, `get`, `refresh`, `snapshot`), `Post`, `Account`, `Feed`. Constants `API = "https://api.x.com/2"`, `KEEP = 12`. |
| `server/src/main.rs` | Reads `X_BEARER_TOKEN`, `X_HANDLES`, `X_POLL_SECONDS`; spawns the loop when `TRACKER` is not `off`. |
| `server/src/api.rs` | `GET /api/news` -> `News::snapshot()`. |
| `web/src/lib/components/app/CreatorNews.svelte` | Home-page section: native post cards, or embedded timelines, or plain follow cards. |
| `web/src/lib/components/app/CreatorChip.svelte` | Avatar + `@handle` pill linking to `https://x.com/{handle}`. |
| `web/src/routes/+page.svelte` | Uses `CreatorChip` (small) in the "Created by" credit above the hero and `CreatorNews` near the bottom. |

## Configuration

| Variable | Default | Meaning |
|---|---|---|
| `X_BEARER_TOKEN` | unset | X API app bearer token. Unset = feature off (`enabled: false`). |
| `X_HANDLES` | `nathanRdev,tlafinas` | Comma-separated handles; spaces and a leading `@` are stripped. |
| `X_POLL_SECONDS` | 1800 | Interval between refreshes. |
| `TRACKER` | on | `off` also stops the news loop. |

These are not in `server/.env.example`.

## How the fetch works (`News::refresh`)

For each handle, in order:

1. If the account id is not cached: `GET {API}/users/by/username/{handle}?user.fields=profile_image_url,name`. Caches `id`, `name`, and avatar (`profile_image_url` with `_normal.` replaced by `_200x200.`).
2. `GET {API}/users/{id}/tweets?max_results=5&exclude=replies,retweets&tweet.fields=created_at,public_metrics`, plus `&since_id={since_id}` once a newest id is known.
3. If the response has no `data`, skip. Otherwise set `since_id = meta.newest_id` and add posts not already in the list.

Then sort all posts by `created_at` descending, keep the newest 12 (`KEEP`), set `last_ok`.

Auth is `Authorization: Bearer {token}`, `User-Agent: actiVIty-news`, 20 s timeout. Any non-2xx response aborts the whole refresh with `"X API {status} for {url}"` (logged as a warning); posts already kept stay.

### Storage

Memory only (`Arc<RwLock<Feed>>`). Nothing goes into SQLite. A restart forgets `since_id` and posts, so the first refresh after start re-reads up to 5 posts per handle.

### Cost

The X API bills per post returned. `README.md` gives about $0.005 per post. Per refresh this is at most 5 posts per handle, and usually 0 once `since_id` is set; at the 1800 s default that stays at cents a month. The user lookup is done once per handle per process.

## `GET /api/news`

```json
{ "enabled": true, "handles": ["nathanRdev", "tlafinas"], "lastFetchedAt": "2026-12-07T18:00:00.123+00:00",
  "posts": [ { "id": "...", "handle": "...", "name": "...", "avatarUrl": "...", "text": "...", "createdAt": "...",
               "url": "https://x.com/{handle}/status/{id}", "likes": 0, "reposts": 0, "replies": 0 } ] }
```

## Front end

`CreatorNews.svelte` fetches `/api/news` on mount.

| State | Shown |
|---|---|
| Loading (`feed === null`) | Two pulsing placeholders |
| `enabled && posts.length > 0` | Up to 6 native cards (avatar, name, `@handle · ago`, text, replies/reposts/likes), each linking to the post |
| Otherwise (feature off, no posts, or fetch failed) | One card per handle with `CreatorChip` and an `<a class="twitter-timeline">`; loads `https://platform.twitter.com/widgets.js` (id `x-widgets`). Re-created on theme change (`mode.current`). |
| Widgets fail (script error, or no `iframe` after 8 s) | "Posts couldn't load here. Read them on X." with a link |

Handles come from the API response, or the hard-coded fallback `['nathanRdev', 'tlafinas']` if the request fails or returns none.

`CreatorChip.svelte` (`handle`, `small`) loads the avatar from `https://unavatar.io/x/{handle}?fallback=false` and shows the first letter if it fails. It does not use the API. The home-page "Created by" credit hard-codes `['tlafinas', 'nathanRdev']`.

## How to change

- **Different accounts:** set `X_HANDLES`. Also update the fallback list in `CreatorNews.svelte` and the credit list in `web/src/routes/+page.svelte` if they should match.
- **More posts:** raise `KEEP` in `news.rs` and the `slice(0, 6)` in `CreatorNews.svelte`. Raising `max_results` raises cost.
- **Persist across restarts:** would need a table and a migration; today it is memory only.

## Gotchas / known inconsistencies

- One failing handle (e.g. a renamed account returning an error) aborts the refresh for the handles after it in that cycle.
- If the user lookup returns no `data`, the id is cached as an empty string and every later timeline call for that handle fails until restart.
- `lastFetchedAt` is RFC 3339 with sub-second precision and `+00:00`, unlike the `Z` format used elsewhere.
- Post `text` is shown as plain text (`whitespace-pre-line`); links and entities are not expanded.

## Related

- [README.md](README.md), [discord-banner.md](discord-banner.md)
- [../backend/config.md](../backend/config.md), [../backend/api.md](../backend/api.md)
- [../frontend/components.md](../frontend/components.md)
