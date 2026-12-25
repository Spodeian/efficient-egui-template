# Contributing & Contributor Agreement

Thank you for contributing to this Spodeian project (`Copyright 2026 Liam (https://github.com/Spodeian)`).

## Branching & Pull Requests

- Target the `dev` branch for all pull requests (`main` is reserved for reviewed releases).
- Ensure formatting (`cargo fmt --check`), lints (`cargo clippy --workspace --all-targets -- -D warnings`), docs (`RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --workspace`), and tests (`cargo test --workspace`) pass before opening a PR.

## Licensing of contributions

This repository is licensed under `MIT OR Apache-2.0`.

1. **Inbound equals outbound:** unless you state otherwise, any contribution you intentionally submit for inclusion, as defined in the Apache-2.0 license, is dual licensed `MIT OR Apache-2.0`, without additional terms.
2. **Originality & Authority (DCO):** you represent that each contribution is your original creation (or that you hold sufficient rights to license it this way) and that you are legally entitled to submit it. Include `Signed-off-by: Name <email>` in commit messages when applicable.

## Template placeholders

`wrangler.toml`, `android/app/build.gradle.kts`, `android/app/src/main/AndroidManifest.xml` and `ios/project.yml` hold `{{project-name}}` or `{{crate_name}}`, which cargo-generate fills in. CI in this repo fills them in before deploying (`static.yml`) and before release builds (`release.yml`). To build the Android or iOS app in this repo, replace the placeholders locally (`com.example.{{crate_name}}` is not a valid Android package name) and do not commit that change.
