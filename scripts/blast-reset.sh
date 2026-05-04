#!/usr/bin/env bash
# blast-reset — back to a clean catalyst slate.
#
# Iteration loop this enables:
#   1. blast migration  → wizard (picks a name, writes migration + primer)
#   2. blast gen all    → emits codegen
#   3. cargo check      → see how it compiles
#   4. ./scripts/blast-reset.sh
#   5. goto 1
#
# What it wipes:
#   - storage/blast/state/resources/*.ron   (per-resource primers)
#   - src/<layer>/generated/                 (every codegen output dir)
#   - untracked dirs under src/database/migrations/ (per `git ls-files`)
#   - the dev database from $DATABASE_URL    (drop + create)
#
# What it preserves:
#   - storage/blast/state/app.ron            (the Blueprint)
#   - tracked baseline migrations            (auth/sessions/fuses + diesel_initial_setup)
#   - everything outside generated/, primers, and untracked migrations
#
# Then re-applies the baseline: blast migrate → blast schema → blast gen all.

set -euo pipefail

cd "$(dirname "$0")/.."
ROOT="$PWD"

if ! command -v blast >/dev/null 2>&1; then
    echo "✗ blast not on PATH — install via ./blast/install.sh first" >&2
    exit 1
fi

if ! git rev-parse --is-inside-work-tree >/dev/null 2>&1; then
    echo "✗ catalyst is not a git repo — reset uses git ls-files to identify baseline migrations" >&2
    exit 1
fi

echo "==> wiping resource primers"
shopt -s nullglob
primers=(storage/blast/state/resources/*.ron)
shopt -u nullglob
if [ "${#primers[@]}" -gt 0 ]; then
    rm -f "${primers[@]}"
    printf '  removed %d primer(s)\n' "${#primers[@]}"
fi

echo "==> wiping untracked content under <layer>/generated/"
# `git clean -fd` removes UNTRACKED files/dirs only — committed baseline
# content (e.g. transport/leptos/generated/pages/login.rs, the auth scaffold
# shipped with catalyst) survives. `git checkout` then resets any tracked
# files blast may have mutated, so the tracked baseline is byte-identical to
# HEAD before we re-run gen.
mapfile -t gen_dirs < <(find src -type d -name generated)
for d in "${gen_dirs[@]}"; do
    git clean -fdq -- "$d" 2>/dev/null || true
done
# `git checkout <pathspec...>` aborts the whole call if any pathspec has
# zero tracked files (e.g. always-empty generated dirs). Walk per-dir and
# only check out dirs that contain tracked content, so a single empty dir
# doesn't strand stale `pub mod <removed>;` lines in baseline mod.rs files.
for d in "${gen_dirs[@]}"; do
    if [ -n "$(git ls-files -- "$d")" ]; then
        git checkout -q -- "$d"
    fi
done
printf '  cleaned %d generated dir(s)\n' "${#gen_dirs[@]}"

echo "==> wiping untracked migrations"
mapfile -t untracked_files < <(git ls-files --others --exclude-standard src/database/migrations)
declare -A seen_dirs=()
for f in "${untracked_files[@]}"; do
    seen_dirs[$(dirname "$f")]=1
done
for d in "${!seen_dirs[@]}"; do
    rm -rf "$d"
    printf '  removed %s\n' "$d"
done

echo "==> resolving DATABASE_URL"
if [ -f .env ]; then
    set -a; source .env; set +a
fi
: "${DATABASE_URL:?DATABASE_URL must be set in .env or environment}"
db_name=$(echo "$DATABASE_URL" | sed -E 's|.*/([^/?]+)(\?.*)?$|\1|')

echo "==> stopping any running blast daemon"
blast stop >/dev/null 2>&1 || true

echo "==> dropping + recreating database '$db_name'"
# --force terminates any straggler connections (postgres 13+); fall back to a
# manual pg_terminate_backend pass for older servers.
if ! dropdb --if-exists --force "$db_name" 2>/dev/null; then
    psql -d postgres -c "SELECT pg_terminate_backend(pid) FROM pg_stat_activity WHERE datname = '$db_name';" >/dev/null 2>&1 || true
    dropdb --if-exists "$db_name"
fi
createdb "$db_name"

echo "==> blast migrate"
blast migrate

echo "==> blast schema"
blast schema

echo "==> blast gen all"
blast gen all

echo
echo "✅ catalyst reset to clean baseline — go scaffold something"
