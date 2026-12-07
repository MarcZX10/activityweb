#!/usr/bin/env bash
# Runs ON THE SERVER as the `deploy` user, piped over SSH by .github/workflows/deploy.yml:
#   ssh deploy@host "bash -s -- <release-id>" < deploy/remote-deploy.sh
# Expects the release tarball at /opt/activity/incoming/<release-id>.tgz containing
# `activity-server` and `web/`.
#
# Steps: unpack into releases/<id>, back up the DB, point `current` at the new
# release, restart, health-check. If the health check fails, point `current`
# back at the previous release and restart that. Never touches the DB file
# itself (only the backup unit reads it). Keeps the newest 5 releases.
set -euo pipefail

RELEASE_ID="${1:?usage: remote-deploy.sh <release-id>}"
ROOT="${ACTIVITY_ROOT:-/opt/activity}"
INCOMING="$ROOT/incoming/$RELEASE_ID.tgz"
RELEASES="$ROOT/releases"
NEW="$RELEASES/$RELEASE_ID"
CURRENT="$ROOT/current"
HEALTH_URL="${HEALTH_URL:-http://127.0.0.1:8080/api/health}"
KEEP=5

log() { printf '[deploy] %s\n' "$*"; }

health_ok() {
  # Up to 30 s for the server to bind, migrate and answer.
  for _ in $(seq 1 30); do
    if [ "$(curl -fsS --max-time 2 "$HEALTH_URL" 2>/dev/null)" = "ok" ] \
       && curl -fsS --max-time 2 -o /dev/null "${HEALTH_URL%/api/health}/"; then
      return 0
    fi
    sleep 1
  done
  return 1
}

switch_to() {
  # Atomic symlink swap: create a temp link, then rename over `current`.
  ln -sfn "$1" "$ROOT/current.tmp"
  mv -T "$ROOT/current.tmp" "$CURRENT"
}

[ -f "$INCOMING" ] || { log "missing $INCOMING"; exit 1; }

log "unpacking $RELEASE_ID"
rm -rf "$NEW"
mkdir -p "$NEW"
tar -xzf "$INCOMING" -C "$NEW"
rm -f "$INCOMING"
chmod 0755 "$NEW/activity-server"
[ -f "$NEW/web/index.html" ] || { log "release has no web/index.html"; exit 1; }

PREV=""
if [ -L "$CURRENT" ]; then
  PREV="$(readlink -f "$CURRENT")"
fi
if [ "$PREV" = "$NEW" ]; then
  log "release $RELEASE_ID is already current; restarting only"
fi

log "backing up the database"
sudo /usr/bin/systemctl start activity-backup.service

log "switching current -> $NEW"
switch_to "$NEW"
sudo /usr/bin/systemctl restart activity.service

if health_ok; then
  log "healthy on $RELEASE_ID"
else
  log "HEALTH CHECK FAILED for $RELEASE_ID"
  if [ -n "$PREV" ] && [ "$PREV" != "$NEW" ] && [ -d "$PREV" ]; then
    log "rolling back to $PREV"
    switch_to "$PREV"
    sudo /usr/bin/systemctl restart activity.service
    if health_ok; then
      log "rollback healthy. If the failed release ran a new migration, the old binary may refuse the DB: restore the pre-deploy backup from /var/backups/activity (see docs/ops/deploy.md)."
    else
      log "ROLLBACK ALSO UNHEALTHY: check 'journalctl -u activity -n 100' and restore the newest backup in /var/backups/activity."
    fi
  else
    log "no previous release to roll back to"
  fi
  exit 1
fi

# Prune old releases, never the current one.
log "pruning old releases (keeping $KEEP)"
ls -1dt "$RELEASES"/*/ 2>/dev/null | tail -n +$((KEEP + 1)) | while read -r dir; do
  dir="${dir%/}"
  [ "$dir" = "$(readlink -f "$CURRENT")" ] && continue
  rm -rf "$dir"
done

log "done"
