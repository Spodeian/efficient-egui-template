# Serverless & Desktop egui Template

[![CI & Test Suite](https://github.com/Spodeian/efficient-egui-template/actions/workflows/ci.yml/badge.svg)](https://github.com/Spodeian/efficient-egui-template/actions/workflows/ci.yml)
[![GitHub Pages](https://github.com/Spodeian/efficient-egui-template/actions/workflows/static.yml/badge.svg)](https://github.com/Spodeian/efficient-egui-template/actions/workflows/static.yml)
[![Rust: 2024 Edition](https://img.shields.io/badge/Rust-2024%20Edition-orange.svg)](https://www.rust-lang.org)
[![egui: 0.38](https://img.shields.io/badge/egui-0.38-blueviolet.svg)](https://github.com/emilk/egui)
[![Cloudflare Pages: v3](https://img.shields.io/badge/Cloudflare%20Pages-Build%20System%20v3-F38020.svg)](https://pages.cloudflare.com)

A production-ready, modular Rust & [`egui 0.38`](https://github.com/emilk/egui) / [`eframe 0.38`](https://docs.rs/eframe) template designed for high-performance **Serverless Web (WASM / Cloudflare Pages / PWA via Trunk)** and **Native Desktop (Windows, macOS, Linux via Winit)** applications.

The app itself is deliberately small: a saved list with system/dark/light theming, an About dialog,
a non-blocking background task example, and browser accessibility via `egui-web-accesskit` and
`egui-focus-recovery`. It shows where state, validation, theming, and the API go, and is meant to be
replaced. See [`ARCHITECTURE.md`](ARCHITECTURE.md).

---

## 🚀 Using this Template

Create a project with `cargo generate`, not GitHub's **"Use this template"** button. The button copies
the files as they are, with their placeholders unfilled and no options applied.

Scaffold a new application directly with optional desktop, PWA, Cloudflare Pages, and Android/iOS module prompts (`cargo-generate.toml`):

```bash
cargo install cargo-generate
cargo generate --git https://github.com/Spodeian/efficient-egui-template --name my-app
cd my-app
```

Available `cargo-generate.toml` template flags (all default to `true`):
- `include_desktop`: Native desktop runner crate (`crates/desktop`)
- `include_pwa`: web app manifest (`public/manifest.json`), service worker (`public/sw.js`), and offline registration
- `include_cloudflare_pages`: Cloudflare configuration (`wrangler.toml`, `deploy.sh`)
- `include_api` (asked when `include_cloudflare_pages` is on): `crates/api`, a JSON API served by the same Cloudflare Worker under `/api/*`
- `include_mobile`: Android/iOS support: the `android_main`/`ios_main` entry points in `crates/app`, the `android/` Gradle and `ios/` XcodeGen host projects, the `scripts/build-android.*` and `scripts/build-ios.*` scripts, the mobile toolchain targets and the `mobile.yml` CI check

Later template changes reach a generated project with `bash tools/template-update.sh`. It reads the
answers in `.template.toml` (keep it committed), merges what changed since, stages the result for you
to review, and leaves conflict markers where you and the template changed the same lines.

> **License:** see [LICENSING.md](LICENSING.md).

### Quickstart

```bash
cargo binstall trunk worker-build    # fast prebuilt CLI install
trunk serve                          # develop web client with live reload
cargo run -p desktop                 # run native desktop app
cargo run -p desktop --release --features mimalloc,parallel  # opt-in mimalloc + rayon
bash scripts/build.sh                # preview build into dist/public
bash scripts/build.sh production     # release build into dist/public
wrangler dev                         # serve the built site + API locally
```

Optional Cargo features (all off by default where they add toolchains or native-only deps):
- `mimalloc` (`desktop`): uses `mimalloc` as the global allocator on native targets (requires a C compiler).
- `parallel` (`shared`, `app`, `desktop`): enables `rayon` for CPU-bound work on non-`wasm32` targets.
- `glow` / `wgpu` (`app`, `desktop`, `egui-app`): renderer selection (`wgpu` is on by default).

---

## 🏛️ Architectural Structure

The workspace is organized into four decoupled, single-responsibility crates, plus the optional `crates/api`:

```mermaid
graph TD
    Shared["crates/shared<br/>(Saved state, validation, API contract, site manifest)"]
    App["crates/app<br/>(Standalone egui app)"]
    Desktop["crates/desktop<br/>(Native Desktop Executable via eframe / Winit)"]
    Web["crates/egui-app<br/>(Trunk WASM web client)"]
    Api["crates/api (optional)<br/>(JSON API on the Cloudflare Worker, /api/*)"]
    Api --> Shared

    App --> Shared
    Desktop --> App
    Desktop --> Shared
    Web --> App
    Web --> Shared
```

- **[`crates/shared`](crates/shared)**: the saved state and its rules (`AppState`, `check_title`), the API's request and response types, and app metadata.
- **[`crates/app`](crates/app)**: `TemplateApp`: the top bar, system/dark/light theme toggle, About window, background task example, the list, and `eframe::Storage` JSON persistence.
- **[`crates/desktop`](crates/desktop)**: Native runner configured with `tracing` logging and native window viewport settings.
- **[`crates/api`](crates/api)** (optional): a JSON API (`axum` on Cloudflare Workers via `workers-rs`). The Worker serves `dist/public` as static files and runs Rust only for `/api/*`, so the app stays a static, offline-capable bundle while the API shares its origin with no CORS. Request and response types live in `shared::api`, so client and server cannot drift. Endpoints: `GET /api/health` and `POST /api/items/summary`; errors are RFC 9457 `application/problem+json`.
- **[`crates/egui-app`](crates/egui-app)**: the browser entrypoint of the app.
- **[`crates/shared/src/site.rs`](crates/shared/src/site.rs)**: basic app metadata (id, name, description).

---

## ✨ What the app shows

- **One UI for browser, desktop and mobile.** `wgpu` by default, `glow` as a feature.
- **Standalone system/dark/light theme & About dialog:** zero private dependencies; dual-licensed `MIT OR Apache-2.0`.
- **Saved state (`eframe::Storage`):** JSON persistence on native and `localStorage` in browsers; unreadable saved data is reported without overwriting.
- **Accessibility:** egui's AccessKit tree is mirrored into the page using public crates.io `egui-web-accesskit` and `egui-focus-recovery`.
- **Offline use** (PWA option) and a **JSON API** (API option) that validates with the same code as the app.

---

## 🛠️ Build Requirements

- **Rust Toolchain**: Automatically managed via [`rust-toolchain.toml`](rust-toolchain.toml) (installs stable with `wasm32-unknown-unknown`).
- **Trunk Bundler**:
  ```bash
  cargo install trunk
  ```
- **Node.js 24 LTS**: (Required for asset minification pipelines, Wrangler edge previews, and Cloudflare Pages compatibility; managed via [`.node-version`](.node-version) / [`.nvmrc`](.nvmrc)):
  ```bash
  nvm use # or fnm use
  ```
- *(Optional)* **wasm-opt** (Binaryen v132+) for release binary size optimization.

---

## 🚀 Development Quickstart

### 1. Run Web App Locally
```bash
trunk serve                          # live-reload web client during UI iteration
```
Or build and serve the full preview bundle (including the optional Cloudflare Worker API):
```bash
bash scripts/build.sh preview
wrangler dev
```

### 2. Run Native Desktop App
```bash
cargo run -p desktop
```

### 3. Run Test Suite
```bash
# Run all workspace tests (shared, app, egui-app, desktop)
cargo test --workspace

# Or with cargo-nextest (faster, parallel execution)
cargo nextest run --workspace
```

### 4. Run WebAssembly Browser Tests
```bash
cargo test -p egui-app --test wasm_tests --target wasm32-unknown-unknown
```

### 5. Run End-to-End Tests (Playwright)
```bash
cd e2e && npm ci && npx playwright install chromium && npx playwright test
```
Needs the built site in `dist/public/` (`bash scripts/build.sh preview`). [TESTING.md](TESTING.md) describes each test layer and what belongs in it.

### 6. Run Static Analysis & Linter
```bash
cargo clippy --workspace --all-targets --all-features -- -D warnings
```

---

## 📦 Production Builds & Deployment

### The web bundle
```bash
bash scripts/build.sh preview        # or production
```
The built app is written to `dist/public/` (with `_headers` and, when enabled, the manifest and service worker). It needs `trunk`, and with the API also `worker-build` and `wrangler` (`npm ci --prefix e2e`, then put `e2e/node_modules/.bin` on your `PATH`).

### Cloudflare Pages (Build System v3)

Deploy directly to Cloudflare Pages using the automated build script:

```bash
bash deploy.sh
```

#### Cloudflare Pages Dashboard Settings:
- **Build System Version**: `v3` (2024/2026 build image)
- **Framework Preset**: `None` (or `Custom`)
- **Build Command**: `bash deploy.sh`
- **Build Output Directory**: `dist/public`
- **Environment Variables**:
  - `NODE_VERSION`: `24`
  - `RUST_VERSION`: `stable` (Optional if `rust-toolchain.toml` is present)
  - `CARGO_HOME`: `/opt/buildhome/.cargo`

#### Local preview and deploying from your machine:
```bash
bash scripts/build.sh preview
wrangler dev
bash scripts/build.sh production && wrangler deploy
```

### GitHub Pages Deployment

The repository includes a ready-to-use GitHub Actions workflow in [`.github/workflows/static.yml`](.github/workflows/static.yml) that builds and deploys the site to GitHub Pages whenever changes are pushed to `main`.

### Native Desktop Binary
```bash
cargo build -p desktop --release
```
The compiled release executable will be located in `target/release/`.

### Mobile (Android and iOS)
```bash
bash scripts/build-android.sh              # debug APK; needs the Android SDK + NDK, Java 17, Gradle 8.9+
bash scripts/build-android.sh assembleRelease   # unsigned release APK
bash scripts/build-ios.sh                  # simulator app; needs macOS, Xcode and XcodeGen
DEVELOPMENT_TEAM=ABCDE12345 bash scripts/build-ios.sh --device   # signed iPhone build
```
`android/` is a Gradle project whose `NativeActivity` loads `crates/app` (`android_main`) as `libapp.so`; open it in Android Studio after the first script run. `ios/project.yml` is an XcodeGen spec for a Swift app that calls `ios_main`; the script generates `ios/App.xcodeproj` from it. App state is saved in each platform's app data folder.

### Releases (`.github/workflows/release.yml`)
Push a tag matching the workspace version in `Cargo.toml` (for example `git tag v0.3.0 && git push origin v0.3.0`). The workflow builds every release type the project includes and attaches them to a **draft** GitHub release for you to review and publish:

| Release type | Artifact |
|---|---|
| Desktop | Windows x64 `.zip`, macOS arm64 and x64 `.tar.gz`, Linux x64 `.tar.gz`, each holding a binary named after the repository |
| Web | the built site as `<name>-<version>-web.zip` |
| Android | APK (`-unsigned.apk` without signing secrets) |
| iOS | simulator `.app` as `-ios-simulator.zip` |

Run the workflow by hand (**Actions → Release → Run workflow**) to build everything as workflow artifacts without tagging. A tag that does not match the version fails before anything is built.

**Signing.** Android APKs are signed when the `ANDROID_KEYSTORE_BASE64` (a base64-encoded keystore), `ANDROID_KEYSTORE_PASSWORD`, `ANDROID_KEY_ALIAS` and `ANDROID_KEY_PASSWORD` secrets are set, and published as `-unsigned.apk` otherwise. Desktop builds are unsigned, so Windows SmartScreen and macOS Gatekeeper warn on first launch. iOS releases carry a simulator build; signed device builds need an Apple developer team (`DEVELOPMENT_TEAM`) and are built locally (see Mobile).

---

## 🧩 Customizing for Your App

1. **Rename Workspace & Metadata**: Update `name`, `version`, `authors`, and `repository` in [`Cargo.toml`](Cargo.toml) and subcrate manifests.
2. **Define your data**: replace `Item` and `AppState` in [`crates/shared/src/models.rs`](crates/shared/src/models.rs).
3. **Build the UI**: replace the list in [`crates/app/src/lib.rs`](crates/app/src/lib.rs).
4. **Update PWA & SEO Tags**: Customize `title`, meta description, OpenGraph tags, and icons in [`crates/egui-app/index.html`](crates/egui-app/index.html) and [`crates/shared/src/site.rs`](crates/shared/src/site.rs) and [`public/manifest.json`](public/manifest.json). Set your domain as `base_url` and in the app page before a production deploy: it checks that address answers.
5. **Add API endpoints** (projects with `crates/api`): put the request and response types in [`crates/shared/src/api.rs`](crates/shared/src/api.rs), so the client and the server share them; add the handler and its route in [`crates/api/src/lib.rs`](crates/api/src/lib.rs), returning `ApiError` for failures so every error is an RFC 9457 problem; then add its cases to [`crates/api/tests/api_tests.rs`](crates/api/tests/api_tests.rs). Storage (KV, D1, R2) is a binding in `wrangler.toml`, read from `env` in `crates/api/src/worker.rs` and passed to the router as state, so the routes stay testable without Cloudflare.

---

## ⚖️ Which template

Use this one for canvas-drawn apps (2D/3D viewports, science, audio or CAD tools). For websites and
DOM-based apps use [`efficient-leptos-template`](https://github.com/Spodeian/efficient-leptos-template).

---

## 🧪 Testing & Quality Assurance

[TESTING.md](TESTING.md) lists every test layer (unit and property, app, API, browser, end-to-end), what each one proves and how to run it. `bash tools/template-check.sh` generates a project for each option set and runs them on it.

---

## 📄 License

See [LICENSING.md](LICENSING.md).
