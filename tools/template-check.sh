#!/usr/bin/env bash
# Generates a project for each set of options, then checks, tests, builds and browses it.
#   bash tools/template-check.sh                                  every set below
#   bash tools/template-check.sh "true true true true true true"  only these (the fields below)
#   bash tools/template-check.sh --files                          generation only, in seconds
# Needs cargo-generate; without --files also trunk, wasm-bindgen, worker-build, wrangler and npm.
# Reads tracked files only: `git add` a new one first.
set -euo pipefail
root=$(cd "$(dirname "$0")/.." && pwd)
# desktop pwa cloudflare_pages mobile api
sets=(
  "false false false false false"
  "true true false true false"
  "true true true false true"
  "false false true true true"
  "false true true true false"
  "true true true true true"
)
files_only=false
[ "${1:-}" != --files ] || { files_only=true; shift; }
[ $# -eq 0 ] || sets=("$@")
# shellcheck source=tools/template-files.sh
. "$root/tools/template-files.sh"

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
# A copy of the tracked files only: cargo-generate would copy target/ too.
mkdir "$work/template"
(cd "$root" && git ls-files -z | xargs -0 tar -c) | tar -x -C "$work/template"
# One build folder for all the projects, so dependencies compile once.
export CARGO_TARGET_DIR=${TEMPLATE_CHECK_TARGET:-$root/target/template-check}

check() { # the five fields above
  desktop=$1 pwa=$2 cloudflare=$3 mobile=$4 api=$5
  local name options=(-d include_desktop="$1" -d include_pwa="$2"
    -d include_cloudflare_pages="$3" -d include_mobile="$4")
  [ "$cloudflare" = false ] || options+=(-d include_api="$api")
  name=check-$(printf %s "$*" | cksum | cut -d' ' -f1)
  # cargo-generate deletes hook files relative to the current folder, so run it from outside.
  (cd "$work" && cargo generate --path "$work/template" --name "$name" --silent --vcs none "${options[@]}")
  cd "$work/$name"
  if ! diff <(expected_files | LC_ALL=C sort) <(find . -type f | sed 's|^\./||' | LC_ALL=C sort); then
    echo "template-check: wrong files (< expected but missing, > not expected)" >&2
    return 1
  fi
  # (`.github` uses `${{ }}`.)
  if grep -rnIE --exclude-dir=.github '(^|[^$])\{\{ *project-name|\{%' .; then
    echo "template-check: unrendered template syntax" >&2
    return 1
  fi
  # Desktop builds keep their saved data under this id, so it must be the project's own.
  grep -qF "id: \"$name\"," crates/shared/src/site.rs
  if $files_only; then
    cd "$root"
    return
  fi
  git init -q && git add -A && git -c user.name=check -c user.email=check@example.com commit -qm generated
  cargo fmt --all -- --check
  cargo clippy --workspace --exclude desktop --all-targets -- -D warnings
  cargo clippy -p app -p shared -p egui-app --target wasm32-unknown-unknown -- -D warnings
  cargo test --workspace --exclude desktop -q
  build() { # preview | production
    bash scripts/build.sh "$1"
  }
  (cd e2e && npm ci --prefer-offline --no-audit --no-fund && npx playwright install chromium)
  PATH="$PWD/e2e/node_modules/.bin:$PATH" build preview
  (cd e2e && CI=1 npx playwright test)
  PATH="$PWD/e2e/node_modules/.bin:$PATH" build production
  cd "$root"
}

# A change to the template reaches a generated project that has its own edits, and a change to the
# same line as one of them is left as a conflict.
replay_check() {
  local template="$work/replay-template" name=replayed
  cp -r "$work/template" "$template"
  commit() { git add -A && git -c user.name=check -c user.email=check@example.com commit -qm "$1"; }
  (cd "$template" && git init -q && commit template)
  # Every question's default answer.
  (cd "$work" && cargo generate --path "$template" --name "$name" --silent --vcs none)
  cd "$work/$name"
  cmp tools/template-update.sh "$template/tools/template-update.sh"
  git init -q && commit generated
  echo '# ours' >>.gitignore
  # The first update must read where to update from here, and keep it.
  sed -i.bak "s|^template = .*|template = \"$template\"|" .template.toml && rm .template.toml.bak
  commit ours
  echo 'dummy template change' >"$template/public/dummy.txt"
  sed -i.bak '1i # theirs' "$template/.gitignore" && rm "$template/.gitignore.bak"
  (cd "$template" && commit dummy)
  # No commit is recorded yet, so this also checks that the first update finds it.
  bash tools/template-update.sh
  grep -qF "template = \"$template\"" .template.toml
  grep -q '# theirs' .gitignore && grep -q '# ours' .gitignore && [ -f public/dummy.txt ]
  grep -qF "commit = \"$(git -C "$template" rev-parse HEAD)\"" .template.toml
  commit updated
  sed -i.bak 's/theirs/theirs, edited/' .gitignore && rm .gitignore.bak
  commit mine
  sed -i.bak 's/theirs/theirs, again/' "$template/.gitignore" && rm "$template/.gitignore.bak"
  (cd "$template" && commit again)
  if bash tools/template-update.sh --template "$template"; then
    echo "template-check: a conflicting template change was not reported" >&2
    return 1
  fi
  grep -q '^<<<<<<<' .gitignore
  cd "$root"
}

echo "=== template-check: replaying a template change"
replay_check

for set in "${sets[@]}"; do
  echo "=== template-check: $set"
  # shellcheck disable=SC2086
  check $set
done
echo "template-check: all sets passed"
