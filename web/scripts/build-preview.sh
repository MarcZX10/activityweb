#!/usr/bin/env bash
# Builds a self-contained static preview (hash routing + a JSON snapshot of the API)
# into web/build-preview. Needs the server built: cargo build --release in server/.
set -euo pipefail
cd "$(dirname "$0")/.."
PREVIEW=1 npx vite build
# The hash-routed shell links its assets from the site root; make them relative so it works under any path.
sed -i 's#"/app/#"./app/#g' build-preview/index.html
sed -i 's#<title>actiVIty</title>#<title>actiVIty preview</title>\n\t\t<meta name="claude:search" content="A preview of actiVIty, a tracker for community GTA VI PC port builds. Browse a ranked table of builds with published scores, open a build for its benchmark, score history and screenshots, compare two builds or estimate performance on your hardware. Dark and light Mesh design with a sidebar and command palette." />#' build-preview/index.html
db=$(mktemp -d)/preview.db
port=8090
DATABASE_URL="sqlite://$db" TRACKER=off BIND="127.0.0.1:$port" WEB_DIR=build ../server/target/release/activity-server >/dev/null 2>&1 &
pid=$!
trap 'kill $pid' EXIT
for _ in $(seq 50); do curl -sf "http://127.0.0.1:$port/api/health" >/dev/null && break; sleep 0.2; done
out=build-preview/data
mkdir -p "$out/builds"
get() { curl -sf "http://127.0.0.1:$port/api/$1" -o "$out/$2"; }
get overview overview.json
get "builds?removed=true" builds-all.json
get "activity?limit=200" activity.json
get method method.json
get estimator estimator.json
for id in $(python3 -c "import json,sys;print(' '.join(b['id'] for b in json.load(open('$out/builds-all.json'))['builds']))"); do
  get "builds/$id" "builds/$id.json"
done
echo "Preview written to web/build-preview"
