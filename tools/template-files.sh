# The files a generated project must hold, no more and no fewer.
# Sourced by tools/template-check.sh, which sets: root desktop pwa cloudflare mobile api.
# shellcheck disable=SC2154
expected_files() {
  git -C "$root" ls-files | while IFS= read -r f; do
    case $f in
      CHANGELOG.md | CONTRIBUTING.md | Cargo.lock | cargo-generate.toml | .github/workflows/template.yml) continue ;;
      tools/template-check.sh | tools/template-files.sh | generated.rhai) continue ;;
      LICENSE-APACHE | LICENSE-MIT) continue ;;
      LICENSE.generated) echo LICENSE; continue ;;
      LICENSING.md) continue ;;
      LICENSING.generated.md) echo LICENSING.md; continue ;;
      crates/desktop/*) [ "$desktop" = true ] || continue ;;
      crates/api/*) [ "$api" = true ] || continue ;;
      wrangler.toml | deploy.sh) [ "$cloudflare" = true ] || continue ;;
      android/* | ios/* | scripts/build-android.* | scripts/build-ios.* | .github/workflows/mobile.yml)
        [ "$mobile" = true ] || continue ;;
      public/manifest.json | public/sw.js) [ "$pwa" = true ] || continue ;;
    esac
    printf '%s\n' "$f"
  done
}
