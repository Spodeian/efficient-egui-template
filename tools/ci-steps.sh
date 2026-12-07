# Mirrors the jobs of .github/workflows/ci.yml, .github/workflows/mobile.yml, .github/workflows/template.yml. Sourced by tools/local-ci.sh, which provides
# `step`, `skip` and `missing` (see there).
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 RUSTC_WRAPPER=""

template_e2e() {
  local status=0
  # Git Bash would rewrite "/" to its install folder.
  MSYS_NO_PATHCONV=1 trunk build --release --public-url "/" || return 1
  if [ -f wrangler.toml ]; then
    cp wrangler.toml "$LOG/wrangler.toml.orig"
    sed -i "s/{{project-name}}/e2e-check/" wrangler.toml
  fi
  (cd e2e && npm ci && npx playwright install chromium && npx playwright test) || status=1
  if [ -f wrangler.toml ]; then cp "$LOG/wrangler.toml.orig" wrangler.toml; fi
  return $status
}
# mobile.yml and template.yml (project generation) are left to GitHub Actions on main.
# The version-bump check compares a release PR with main; GitHub Actions does it there.
step "licences and advisories" cargo deny --all-features check licenses advisories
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
step "clippy wasm32" cargo clippy -p app -p shared -p web --target wasm32-unknown-unknown -- -D warnings
if [ -f crates/api/Cargo.toml ]; then step "clippy api wasm32" cargo clippy -p api --target wasm32-unknown-unknown -- -D warnings; fi
step "docs" cargo doc --no-deps --workspace --exclude desktop
step "examples and benches" cargo check -p shared --examples --benches
step "tests" cargo nextest run --workspace --exclude desktop --profile ci
if [ -n "${CHROMEDRIVER:-}" ]; then
  step "wasm browser tests" env CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_RUNNER=wasm-bindgen-test-runner \
    WASM_BINDGEN_TEST_TIMEOUT=60 cargo test -p web --test wasm_tests --target wasm32-unknown-unknown
else
  skip "wasm browser tests" "set CHROMEDRIVER to match your Chrome"
fi
if command -v trunk >/dev/null && command -v npx >/dev/null; then
  step "e2e" template_e2e
else
  missing "e2e" "trunk npx"
fi
