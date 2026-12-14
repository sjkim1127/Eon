#!/usr/bin/env bash
# Runs the current eon-bench harness against another Eon revision.
#
#   scripts/bench_at_ref.sh <git-ref> <out.json> [eon-bench options...]
#
# The ref is checked out into a temporary worktree, this checkout's
# crates/eon-bench is copied into it and added to the workspace, and the suite
# runs there in release mode. eon-bench only uses dependencies that every
# supported revision already locks, so the only Cargo.lock change in the
# temporary worktree is the eon-bench entry itself; the script prints that diff
# so it can be checked. Used to produce the committed baselines in
# crates/eon-bench/baselines/.
set -euo pipefail

if [[ $# -lt 2 ]]; then
  echo "usage: $0 <git-ref> <out.json> [eon-bench options...]" >&2
  exit 2
fi

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
REF="$1"
OUT="$(cd "$(dirname "$2")" && pwd)/$(basename "$2")"
shift 2

WORK="$(mktemp -d)"
cleanup() {
  git -C "$ROOT_DIR" worktree remove --force "$WORK/eon" >/dev/null 2>&1 || true
  rm -rf "$WORK"
}
trap cleanup EXIT

git -C "$ROOT_DIR" worktree add --detach "$WORK/eon" "$REF" >/dev/null
COMMIT="$(git -C "$WORK/eon" rev-parse HEAD)"
HARNESS="$(git -C "$ROOT_DIR" rev-parse HEAD)"

rm -rf "$WORK/eon/crates/eon-bench"
mkdir -p "$WORK/eon/crates/eon-bench"
cp -R "$ROOT_DIR/crates/eon-bench/Cargo.toml" "$ROOT_DIR/crates/eon-bench/build.rs" \
  "$ROOT_DIR/crates/eon-bench/src" "$WORK/eon/crates/eon-bench/"

python3 - "$WORK/eon/Cargo.toml" <<'PY'
import re, sys
path = sys.argv[1]
text = open(path, encoding="utf-8").read()
if '"crates/eon-bench"' not in text:
    text, n = re.subn(r'(members\s*=\s*\[[^\]]*?)(\s*\])', r'\1\n    "crates/eon-bench",\2', text, count=1)
    if n != 1:
        sys.exit("could not add crates/eon-bench to the workspace members")
open(path, "w", encoding="utf-8").write(text)
PY

cd "$WORK/eon"
cargo build --release -p eon-bench
echo "Cargo.lock changes in the temporary worktree (expected: the eon-bench entry only):" >&2
git diff --stat -- Cargo.lock >&2
./target/release/eon-bench "$@" \
  --note "Eon ${REF} (${COMMIT}) measured with the eon-bench harness from ${HARNESS}" \
  --out "$OUT"
