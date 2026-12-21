#!/bin/sh
# Restore a custom-format Vimto dump through the production compose PostgreSQL
# service. Run from the repository root on the VPS (or against any Compose stack
# with the same `postgres` service).
#
# Usage:
#   ./scripts/restore-postgres.sh [--yes] <vimto-YYYYMMDDTHHMMSSZ.dump>
#
# Environment:
#   COMPOSE_FILE        default: infrastructure/docker-compose.prod.yml
#   ENV_FILE            default: .env
#   RESTORE_DB          target database, default: vimto
#   RESTORE_CREATE_DB=1 create the target database if it does not exist (drills)
#
# By default the dump is restored into the existing target database with
# --clean --if-exists. For a clean full recovery, drop and recreate the database
# first as shown in infrastructure/README.md.

set -eu

COMPOSE_FILE="${COMPOSE_FILE:-infrastructure/docker-compose.prod.yml}"
ENV_FILE="${ENV_FILE:-.env}"

usage() {
    cat <<'EOF'
Usage: restore-postgres.sh [--yes] <backup.dump>

Restores a pg_dump custom-format file into the compose `postgres` service.
  --yes               skip interactive confirmation

Environment:
  RESTORE_DB          target database name (default: vimto)
  RESTORE_CREATE_DB=1 create the target database first if missing (for drills)
  COMPOSE_FILE        default: infrastructure/docker-compose.prod.yml
  ENV_FILE            default: .env
EOF
}

ASSUME_YES=0
DUMP_FILE=""
for arg in "$@"; do
    case "$arg" in
        --yes) ASSUME_YES=1 ;;
        -h|--help) usage; exit 0 ;;
        -*) echo "ERROR: unknown option: $arg" >&2; usage >&2; exit 2 ;;
        *)
            if [ -n "$DUMP_FILE" ]; then
                echo "ERROR: multiple dump files given" >&2
                usage >&2
                exit 2
            fi
            DUMP_FILE="$arg"
            ;;
    esac
done

[ -n "$DUMP_FILE" ] || { usage >&2; exit 2; }
[ -f "$DUMP_FILE" ] || { echo "ERROR: backup file not found: $DUMP_FILE" >&2; exit 1; }
command -v docker >/dev/null 2>&1 || { echo "ERROR: docker is required" >&2; exit 1; }

TARGET_DB="${RESTORE_DB:-vimto}"
CREATE_DB="${RESTORE_CREATE_DB:-0}"

case "$TARGET_DB" in
    ''|*[!a-zA-Z0-9_]*)
        echo "ERROR: RESTORE_DB must match [A-Za-z0-9_]+, got: $TARGET_DB" >&2
        exit 2
        ;;
esac
case "$CREATE_DB" in
    0|1) ;;
    *) echo "ERROR: RESTORE_CREATE_DB must be 0 or 1" >&2; exit 2 ;;
esac

compose() {
    docker compose --env-file "$ENV_FILE" -f "$COMPOSE_FILE" "$@"
}

if [ "$ASSUME_YES" != "1" ]; then
    printf 'Restore %s into database "%s"? Matching objects will be dropped. Type yes to continue: ' "$DUMP_FILE" "$TARGET_DB"
    read -r answer || answer=""
    [ "$answer" = "yes" ] || { echo "Aborted."; exit 1; }
fi

if [ "$CREATE_DB" = "1" ]; then
    echo "Ensuring target database exists: ${TARGET_DB}"
    compose exec -T -e RESTORE_TARGET_DB="$TARGET_DB" postgres sh -eu -c '
        export PGPASSWORD="$POSTGRES_PASSWORD"
        if ! psql --host=127.0.0.1 --username="$POSTGRES_USER" --dbname=postgres --tuples-only --no-align \
            --command="SELECT 1 FROM pg_database WHERE datname = '\''$RESTORE_TARGET_DB'\''" | grep -qx 1; then
            createdb --host=127.0.0.1 --username="$POSTGRES_USER" "$RESTORE_TARGET_DB"
            echo "Created database $RESTORE_TARGET_DB"
        fi
    '
fi

echo "Restoring ${DUMP_FILE} into ${TARGET_DB}..."
compose exec -T -e RESTORE_TARGET_DB="$TARGET_DB" postgres sh -eu -c '
    export PGPASSWORD="$POSTGRES_PASSWORD"
    exec pg_restore --host=127.0.0.1 --port=5432 --username="$POSTGRES_USER" \
        --dbname="$RESTORE_TARGET_DB" --clean --if-exists --no-owner --no-privileges \
        --exit-on-error --single-transaction
' < "$DUMP_FILE"

echo "Restore complete. Verify with the queries in infrastructure/README.md."
