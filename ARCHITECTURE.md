# Architecture Guide · `efficient-egui-template`

The template is a standalone `egui` / `eframe` app for the browser, desktop and mobile with zero private dependencies (uses public crates.io `egui-web-accesskit` and `egui-focus-recovery` on `wasm32`).
site kit. The app is a small saved list, there to be replaced.

---

## 1. Immediate-Mode Workspace

```mermaid
graph TD
    Shared["crates/shared<br/>State · Rules · API contract · Site manifest"]
    App["crates/app<br/>TemplateApp on the site kit shell"]
    Desktop["crates/desktop<br/>Native eframe / Winit Executable · wgpu/glow · mimalloc Global Allocator"]
    Web["crates/egui-app<br/>Trunk WASM client at /app/ · WebRunner (#egui_canvas)"]

    App --> Shared
    Desktop --> App
    Desktop --> Shared
    Web --> App
    Web --> Shared
```

| Crate | Features | Responsibility |
|---|---|---|
| `crates/shared` | *(default)* | `AppState`, `Item`, `check_title`, the API's types and `summarize`, and `SITE`. |
| `crates/app` | `accesskit`, `persistence`, `wgpu` *(or `glow`)* | `TemplateApp`: the kit shell, the list, and saving. |
| `crates/desktop` | `accesskit`, `persistence`, `wgpu` *(or `glow`)* | Native desktop executable (`winit` viewport min `320x240`, `mimalloc` allocator, `tracing` console diagnostics (`tracing-subscriber`)). |
| `crates/egui-app` | `accesskit`, `persistence`, `wgpu` *(or `glow`)* | WebAssembly entrypoint booting `eframe::WebRunner` on `#egui_canvas`, with the page registering a service worker. With the `accesskit` feature, `egui-web-accesskit` mirrors egui's AccessKit tree into an HTML/ARIA overlay for screen readers. |

`crates/api` (the optional Cloudflare Worker JSON API) and `crates/xtask` (`cargo xtask` site build) are the other two workspace members.

---

Without `include_xtask` (the default for generated projects) there is no `xtask` crate: Trunk
builds the app at `/`, and `scripts/build.sh` adds the Worker.

---

## 2. Graphics Backends

`wgpu` is the default (Vulkan, Metal, DirectX 12, or WebGPU with eframe's fallback). Build with
`--no-default-features --features accesskit,persistence,glow` for OpenGL / WebGL2.

---

## 3. State and Preferences

- `TemplateApp` owns `AppState` and saves it as JSON in eframe's storage (`localStorage` in the
  browser, a file natively; mobile hosts pass their data folder). Saved data that cannot be read is
  reported and not written over.
- Display choices are the site kit's `Preferences`: `localStorage` in the browser, shared with the
  static pages, and eframe's storage natively.

---

## 4. WebAssembly Target Features (`.cargo/config.toml`)

- `.cargo/config.toml` configures `wasm32-unknown-unknown` with `-C target-feature=+bulk-memory,+mutable-globals,+nontrapping-fptoint,+sign-ext,+reference-types`.
- Keep these flags aligned with `wasm-opt` / `Trunk` so browsers without SIMD or extra proposals remain supported.
