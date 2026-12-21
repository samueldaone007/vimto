#!/bin/sh
# PostgreSQL backup helper for Vimto.
#
# Host usage (from the repository root; Docker + prod stack required):
#   ./scripts/backup-postgres.sh
#   COMPOSE_FILE=infrastructure/docker-compose.prod.yml ENV_FILE=.env ./scripts/backup-postgres.sh
#
# In-container usage (entrypoint of the prod compose `backup` service):
#   backup-postgres.sh --loop   # run immediately, then every BACKUP_INTERVAL_SECONDS
#   backup-postgres.sh --once   # run one backup and exit
#
# Connection uses libpq env vars (PGHOST, PGPORT, PGDATABASE, PGUSER, PGPASSWORD)
# or DATABASE_URL when set. No credential is accepted on the command line.

set -eu

COMPOSE_FILE="${COMPOSE_FILE:-infrastructure/docker-compose.prod.yml}"
ENV_FILE="${ENV_FILE:-.env}"

# On the host, run a one-off container from the `backup` service definition.
if [ "${VIMTO_BACKUP_IN_CONTAINER:-0}" != "1" ]; then
    case "${1:-}" in
        -h|--help)
            printf '%s\n' "Usage: $0"
            printf '%s\n' "Runs a one-off backup through the compose 'backup' service."
            printf '%s\n' "Dumps are written under infrastructure/backups/."
            exit 0
            ;;
        "")
            ;;
        *)
            echo "ERROR: host wrapper takes no arguments except --help" >&2
            exit 2
            ;;
    esac
    command -v docker >/dev/null 2>&1 || {
        echo "ERROR: docker is required on the host" >&2
        exit 1
    }
    exec docker compose --env-file "$ENV_FILE" -f "$COMPOSE_FILE" run --rm --no-deps backup --once
fi

log() {
    printf '%s [backup] %s\n' "$(date -u +%Y-%m-%dT%H:%M:%SZ)" "$*"
}

die() {
    log "ERROR: $*" >&2
    exit 1
}

usage() {
    printf '%s\n' "Usage: $0 [--once|--loop]"
}

MODE=once
case "${1:---once}" in
    --once) MODE=once ;;
    --loop) MODE=loop ;;
    -h|--help) usage; exit 0 ;;
    *) usage >&2; exit 2 ;;
esac

BACKUP_DIR="${BACKUP_DIR:-/backups}"
RETENTION_DAYS="${BACKUP_RETENTION_DAYS:-14}"
INTERVAL_SECONDS="${BACKUP_INTERVAL_SECONDS:-86400}"

case "$RETENTION_DAYS" in
    ''|*[!0-9]*|0) die "BACKUP_RETENTION_DAYS must be a positive integer" ;;
esac
case "$INTERVAL_SECONDS" in
    ''|*[!0-9]*|0) die "BACKUP_INTERVAL_SECONDS must be a positive integer" ;;
esac

command -v pg_dump >/dev/null 2>&1 || die "pg_dump is not installed"
umask 077
mkdir -p "$BACKUP_DIR" || die "cannot create backup directory: $BACKUP_DIR"

run_backup() {
    timestamp="$(date -u +%Y%m%dT%H%M%SZ)"
    name="vimto-${timestamp}.dump"
    final="${BACKUP_DIR}/${name}"
    partial="${BACKUP_DIR}/.${name}.partial"
    rm -f "$partial"

    log "starting pg_dump -> ${final}"
    if [ -n "${DATABASE_URL:-}" ]; then
        if ! pg_dump --dbname="$DATABASE_URL" --format=custom --compress=6 --no-owner --no-privileges --lock-wait-timeout=60000 --file="$partial"; then
            rm -f "$partial"
            log "ERROR: pg_dump failed"
            return 1
        fi
    else
        if ! pg_dump --format=custom --compress=6 --no-owner --no-privileges --lock-wait-timeout=60000 --file="$partial"; then
            rm -f "$partial"
            log "ERROR: pg_dump failed"
            return 1
        fi
    fi

    mv "$partial" "$final"

    # Optional offsite hook. Stock postgres:17-alpine does not contain rclone;
    # see infrastructure/README.md for custom-image and host-side options.
    if [ -n "${BACKUP_REMOTE:-}" ]; then
        if command -v rclone >/dev/null 2>&1; then
            if rclone copy "$final" "$BACKUP_REMOTE"; then
                log "offsite copy complete: ${BACKUP_REMOTE}"
            else
                log "WARN: rclone copy failed for ${final}; local backup is intact"
            fi
        else
            log "WARN: BACKUP_REMOTE is set but rclone is not installed; skipping offsite copy"
        fi
    fi

    size_bytes="$(wc -c < "$final" | tr -d ' ')"
    log "backup complete: ${final} (${size_bytes} bytes)"

    # Approximate calendar retention: remove dumps older than RETENTION_DAYS.
    find "$BACKUP_DIR" -maxdepth 1 -type f -name 'vimto-*.dump' -mtime "+${RETENTION_DAYS}" -exec rm -f {} \;
    log "retention applied: keeping dumps newer than ${RETENTION_DAYS} days"
}

if [ "$MODE" = "once" ]; then
    run_backup
    exit 0
fi

trap 'log "termination signal received; exiting"; exit 0' TERM INT
log "backup loop started: interval=${INTERVAL_SECONDS}s retention=${RETENTION_DAYS}d dir=${BACKUP_DIR}"
while :; do
    if ! run_backup; then
        log "backup attempt failed; retrying after ${INTERVAL_SECONDS}s"
    fi
    sleep "$INTERVAL_SECONDS" &
    wait "$!" || true
done
