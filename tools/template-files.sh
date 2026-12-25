# The files a generated project must hold, no more and no fewer (ecosystem plan §6.3): the
# tracked files, less what the chosen options leave out. Sourced by tools/template-check.sh,
# which sets: root xtask desktop pwa cloudflare mobile api.
# shellcheck disable=SC2154
expected_files() {
  git -C "$root" ls-files | while IFS= read -r f; do
    case $f in
      # For the template itself.
      CHANGELOG.md | CONTRIBUTING.md | Cargo.lock | cargo-generate.toml | .github/workflows/template.yml) continue ;;
      tools/template-check.sh | tools/template-files.sh | generated.rhai) continue ;;
      LICENSE-APACHE | LICENSE-MIT) continue ;;
      LICENSE.generated) echo LICENSE; continue ;;
      LICENSING.md) continue ;;
      LICENSING.generated.md) echo LICENSING.md; continue ;;
      crates/desktop/*) [ "$desktop" = true ] || continue ;;
      crates/api/*) [ "$api" = true ] || continue ;;
      crates/xtask/*) [ "$xtask" = true ] || continue ;;
      wrangler.toml | deploy.sh) [ "$cloudflare" = true ] || continue ;;
      android/* | ios/* | scripts/build-android.* | scripts/build-ios.* | .github/workflows/mobile.yml)
        [ "$mobile" = true ] || continue ;;
      public/manifest.json) [ "$pwa" = true ] || continue ;;
      # Moved into place without xtask, dropped with it.
      options/*)
        [ "$xtask" = false ] || continue
        case ${f#options/no-xtask/} in
          Trunk.toml) echo Trunk.toml ;;
          index.html) echo crates/egui-app/index.html ;;
          _headers) echo public/_headers ;;
          sw.js) [ "$pwa" = false ] || echo public/sw.js ;;
          manifest.json) ;; # replaces public/manifest.json
          scripts/*) echo "${f#options/no-xtask/}" ;;
          *) echo "$f" ;;
        esac
        continue ;;
      Trunk.toml | crates/egui-app/index.html) [ "$xtask" = true ] || continue ;;
    esac
    printf '%s\n' "$f"
  done
}
