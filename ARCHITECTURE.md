# Architecture Guide · `efficient-egui-template`

This template targets **high-frequency interactive GUIs, 2D/3D visualizations, audio/CAD/science workbenches, and single-binary native + WASM applications** built on **`egui 0.38` / `eframe 0.38`**.

---

## 1. Immediate-Mode Workspace

```mermaid
graph TD
    Shared["crates/shared<br/>Domain Models · WGSL Shaders · Export/Import"]
    App["crates/app<br/>TemplateApp · spodeian-ui (CommandPalette, UndoStack, ThemePicker, FramePacer) · Analytics Canvas"]
    Desktop["crates/desktop<br/>Native eframe / Winit Executable · wgpu/glow · mimalloc Global Allocator"]
    Web["crates/egui-app<br/>Trunk WASM client at /app/ · WebRunner (#egui_canvas) · #state= hash loader"]

    App --> Shared
    Desktop --> App
    Desktop --> Shared
    Web --> App
    Web --> Shared
```

| Crate | Features | Responsibility |
|---|---|---|
| `crates/shared` | *(default)* | Pure Rust domain entities (`Item`, `ItemCollection`, `AppState`, `AccessibilityPreferences`), `ParametricPreviewConfig`, bundled `PARAMETRIC_HARMONIC_WGSL_SHADER`, and JSON/CSV/BSON/SVG/HTML/`#state=` interchange. |
| `crates/app` | `accesskit`, `persistence`, `wgpu` *(or `glow`)* | Immediate-mode UI (`TemplateApp`), `spodeian-ui` shell widgets (`CommandPaletteWidget`, `UndoStack`, `LogConsoleWidget`, `ReactiveFramePacer`), interactive 2D pan/zoom canvas, Zen Mode (`F11`), and the `storage_manager` module. |
| `crates/desktop` | `accesskit`, `persistence`, `wgpu` *(or `glow`)* | Native desktop executable (`winit` viewport min `320x240`, `mimalloc` allocator, `tracing` console diagnostics (`spodeian_telemetry::init_default`)). |
| `crates/egui-app` (package `web`) | `accesskit`, `persistence`, `wgpu` *(or `glow`)* | WebAssembly entrypoint booting `eframe::WebRunner` on `#egui_canvas`, mirroring egui's AccessKit tree into an HTML/ARIA overlay for screen readers (`spodeian_ui::web::install_accesskit`, behind the `accesskit` feature), loading `#state=` URL hashes on launch, and registering the service worker that `cargo xtask build` writes. |

`crates/api` (the optional Cloudflare Worker JSON API) and `crates/xtask` (`cargo xtask` site build) are the other two workspace members.

---

Without `include_xtask` (the default for generated projects) there is no `xtask` crate: Trunk
builds the app at `/`, and `scripts/build.sh` adds the Worker.

---

## 2. Graphics Backends (`wgpu` vs. `glow`) & WGSL Compute

- **Default (`wgpu`)**: Compiles `eframe/wgpu` targeting **Vulkan / Metal / DirectX 12** natively and **WebGPU** (with automatic fallback inside `eframe`) on modern browsers.
- **Compatibility (`--no-default-features --features accesskit,persistence,glow`)**: Targets OpenGL / WebGL2 for older VMs or environments lacking WebGPU drivers. Call `app::active_renderer_label()` to inspect the compiled backend.
- **Compute Shader Alignment**: `shared::PARAMETRIC_HARMONIC_WGSL_SHADER` provides a standalone `@compute @workgroup_size(64)` WGSL kernel matching `ParametricPreviewConfig::evaluate_harmonic_wgsl_cpu_reference()` for GPU-accelerated compute integration through a `wgpu` compute pipeline.

---

## 3. Compute & Preview Sampling

- `ParametricPreviewConfig::sample_points` and `batch_harmonic_sweep` evaluate sequentially without pulling a thread pool into the default template.
- Add `spodeian-parallel` when your app has CPU-bound batch work large enough to benefit from native parallelism.

---

## 4. Frame Pacing, Persistence & Safe State Sharing

- **Battery & Browser Frame Pacing (`ReactiveFramePacer`)**: Suppresses busy-loop repaints when idle and boosts cadence smoothly during hover/drag animations or modal transitions.
- **Multi-Tier Storage & Backup**: The `storage_manager` module keeps the state in one IndexedDB record on web (loaded once, saved asynchronously and coalesced) and in eframe's storage file on desktop, while preserving schema evolution (`schema_version` + `StateMigrator`).
- **Non-Destructive `#state=` URL Sharing**: Opening a `#state=` URL snapshots the user's pre-existing local workspace before rendering the shared preview banner (`Save Locally` vs. `Restore Local Data`).

---

## 5. WebAssembly Target Features (`.cargo/config.toml`)

- `.cargo/config.toml` configures `wasm32-unknown-unknown` with `-C target-feature=+bulk-memory,+mutable-globals,+nontrapping-fptoint,+sign-ext,+reference-types`.
- Keep these flags aligned with `wasm-opt` / `Trunk` so browsers without SIMD or extra proposals remain supported.
