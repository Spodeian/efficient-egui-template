# This repo's checks. Sourced by tools/local-ci.sh, which explains `step`, `fresh`, `slow`,
# `skip`, `gap` and `missing`. GitHub Actions repeats them on `main` (.github/workflows).

# The versions CI installs (tools/tool-versions). A different one here is only a note: this
# machine's tools are yours.
tool_versions() {
  local tool want have
  while read -r tool want; do
    command -v "$tool" >/dev/null || continue
    have=$("$tool" --version 2>/dev/null | head -n 1)
    grep -qwF "${want%$'\r'}" <<<"$have" || echo "note: CI uses $tool ${want%$'\r'}, this machine has: $have"
  done <tools/tool-versions
}
[ ! -f tools/tool-versions ] || tool_versions

site_build() { if [ -d crates/xtask ]; then cargo xtask build --env preview; else bash scripts/build.sh preview; fi; }
# A subshell, so that moving into the copy below stays inside it.
template_e2e() (
  # wrangler refuses the template's placeholder name, which the build and the browser tests both
  # read. So the template itself is browsed in an ignored copy: a killed run changes no tracked
  # file. A generated project has a real name and runs where it is.
  if grep -qs '[{][{]project-name}}' wrangler.toml; then
    # Its own build folder: an xtask built from the real tree reads that tree's files.
    export CARGO_TARGET_DIR="$PWD/target/e2e-copy"
    copy=.stage/e2e
    mkdir -p "$copy/e2e"
    # Only the installed packages are kept from the last run.
    find "$copy" -mindepth 1 -maxdepth 1 ! -name e2e -exec rm -rf {} +
    find "$copy/e2e" -mindepth 1 -maxdepth 1 ! -name node_modules -exec rm -rf {} +
    git ls-files -z | xargs -0 tar -c | tar -x -C "$copy" || exit 1
    cd "$copy" || exit 1
    sed -i "s/[{][{]project-name}}/e2e-check/" wrangler.toml
  fi
  (
    cd e2e || exit 1
    # Reinstall only when the lockfile changed since the last install (hash kept in node_modules).
    lock_hash=$(git hash-object package-lock.json)
    if [ ! -d node_modules ] || [ "$(cat node_modules/.lock-hash 2>/dev/null)" != "$lock_hash" ]; then
      npm ci && echo "$lock_hash" >node_modules/.lock-hash || exit 1
    fi
    # The Playwright version decides the browser build, so the marker is tied to the lockfile too.
    if [ ! -f node_modules/.browser-hash ] || [ "$(cat node_modules/.browser-hash)" != "$lock_hash" ]; then
      npx playwright install chromium && echo "$lock_hash" >node_modules/.browser-hash || exit 1
    fi
  ) \
    && PATH="$PWD/e2e/node_modules/.bin:$PATH" site_build \
    && (cd e2e && npx playwright test)
)
# Seconds, so never skipped: each option set holds exactly its files. The full matrix is
# `bash tools/template-check.sh`. A generated project has neither.
if [ -f tools/template-check.sh ]; then
  if command -v cargo-generate >/dev/null; then
    step "template file sets" bash tools/template-check.sh --files
  else
    missing "template file sets" cargo-generate
  fi
fi
# mobile.yml and template.yml (project generation) are left to GitHub Actions on main.
# The version-bump check compares a release PR with main; GitHub Actions does it there.
fresh "licences and advisories" cargo deny --all-features check licenses advisories
step "fmt" cargo fmt --all -- --check
no_big_files() {
  local f big=0
  while IFS= read -r -d '' f; do
    if [ -f "$f" ] && [ "$(wc -c <"$f")" -gt 2097152 ]; then echo "over 2 MB: $f"; big=1; fi
  done < <(git ls-files -z)
  return $big
}
step "no tracked file over 2 MB" no_big_files
step "clippy" cargo clippy --workspace --exclude desktop --all-targets --all-features -- -D warnings
step "clippy wasm32" cargo clippy -p app -p shared -p egui-app --target wasm32-unknown-unknown -- -D warnings
if [ -f crates/api/Cargo.toml ]; then step "clippy api wasm32" cargo clippy -p api --target wasm32-unknown-unknown -- -D warnings; fi
slow step "docs" cargo doc --no-deps --workspace --exclude desktop
# desktop needs the system toolchain, so it is left to GitHub Actions.
test_pkgs=()
for p in api app shared egui-app xtask; do
  if in_scope "$p" && { [ "$p" != api ] || [ -f crates/api/Cargo.toml ]; } && { [ "$p" != xtask ] || [ -d crates/xtask ]; }; then test_pkgs+=(-p "$p"); fi
done
if [ ${#test_pkgs[@]} -gt 0 ]; then
  _all_pkgs=("${PKGS[@]}")
  PKGS=("${test_pkgs[@]}")
  step "tests" run_tests --profile ci
  PKGS=("${_all_pkgs[@]}")
else
  skip "tests" "only desktop changed"
fi
if [ -n "${CHROMEDRIVER:-}" ]; then
  slow step "wasm browser tests" env CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_RUNNER=wasm-bindgen-test-runner \
    WASM_BINDGEN_TEST_TIMEOUT=60 cargo test -p egui-app --test wasm_tests --target wasm32-unknown-unknown
else
  slow gap "wasm browser tests" "set CHROMEDRIVER to match your Chrome"
fi
if command -v trunk >/dev/null && command -v npx >/dev/null && { [ ! -d crates/api ] || command -v worker-build >/dev/null; }; then
  slow step "e2e" template_e2e
else
  slow missing "e2e" "trunk npx worker-build"
fi
