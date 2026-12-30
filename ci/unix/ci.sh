#!/usr/bin/env bash
# The lint and tests of .github/workflows/ci.yml's `backend` and `frontend` jobs,
# with the same flags. When this file and the workflow disagree, the workflow is
# right and this is stale.
#
# It runs on whatever machine it is invoked on and installs nothing. From this
# working tree, in a copy of it with its own cargo target dir:
#
#   ci/unix/remote.sh              # here
#   ci/unix/remote.sh -H macvm     # on macvm
#
# Not here: the end-to-end suite (scripts/e2e.sh) and packaging.
set -euo pipefail

cd "$(dirname "$0")/../.."
# A non-interactive ssh shell skips the profile that puts these on PATH.
export PATH="$HOME/.cargo/bin:$HOME/.bun/bin:$PATH:/opt/homebrew/bin"

step() {
    local name=$1; shift
    echo ''
    echo "== $name =="
    echo "   $*"
    "$@"
}

echo '== toolchain =='
uname -sm
rustc --version
cargo --version
cargo clippy --version
bun --version
[ -z "${CARGO_TARGET_DIR:-}" ] || echo "   CARGO_TARGET_DIR=$CARGO_TARGET_DIR"

# build.rs builds and embeds the frontend, and installs its packages first.
step 'Backend: clippy' cargo clippy --locked --all-targets -- -D warnings
step 'Backend: test' cargo test --locked
step 'Backend: CLI smoke test' cargo run --locked -- --help
cd frontend
step 'Frontend: install' bun install --frozen-lockfile
step 'Frontend: lint' bun run lint --reporter=rdjson
step 'Frontend: typecheck' bun run typecheck

echo ''
echo 'all steps passed'
