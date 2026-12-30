#!/usr/bin/env bash
# What each target of a release made without GitHub Actions builds
# (scripts/publish-release.sh; the contract is at the top of
# ../devtools/release/publish-release.sh). It makes what
# .github/workflows/build.yml makes: change the two together.
set -euo pipefail

cd "$(dirname "$0")/../.."

case $1 in
  prepare)
    # Built once and embedded by every target.
    cd frontend
    bun install --frozen-lockfile
    bun run build
    rm -rf node_modules
    exit 0 ;;
  linux-amd64) asset=s3browser-linux-x86_64 ;;
  linux-arm64) asset=s3browser-linux-arm64 ;;
  macos-arm64) asset=s3browser-macos-arm64 ;;
  *) echo "no target $1" >&2; exit 2 ;;
esac

S3BROWSER_PREBUILT_FRONTEND=frontend/dist cargo build --release --locked
binary="${CARGO_TARGET_DIR:-target}/release/s3browser"
got="$("$binary" --version)"
[ "$got" = "s3browser $RELEASE_VERSION" ] || { echo "expected s3browser $RELEASE_VERSION, built: $got" >&2; exit 1; }
install -m 755 "$binary" "tmp/release/$asset"

case $1 in
  linux-*)
    # packaging/Dockerfile compiles nothing: its context is a release tree.
    mkdir -p tmp/image/bin tmp/image/share/doc/s3browser
    install -m 755 "$binary" tmp/image/bin/s3browser
    install -m 644 config.toml.example tmp/image/share/doc/s3browser/ ;;
esac
