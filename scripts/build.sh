#!/usr/bin/env bash
# Builds the app into dist/ with the standard tools.
#   bash scripts/build.sh              preview: faster to build, kept out of search engines
#   bash scripts/build.sh production
set -euo pipefail
cd "$(dirname "$0")/.."
case ${1:-preview} in
  preview) flags=(--cargo-profile preview) robots='Disallow: /' ;;
  production) flags=(--release) robots='Allow: /' ;;
  *) echo "usage: build.sh [preview|production]" >&2; exit 2 ;;
esac
rm -rf dist
trunk build "${flags[@]}"
printf 'User-agent: *\n%s\n' "$robots" >dist/public/robots.txt
if [ "$robots" = 'Disallow: /' ] && [ -f dist/public/_headers ]; then
  printf '\n/*\n  X-Robots-Tag: noindex, nofollow\n' >>dist/public/_headers
fi
if [ -d crates/api ]; then
  (cd crates/api && worker-build --release --out-dir ../../dist/worker)
fi
