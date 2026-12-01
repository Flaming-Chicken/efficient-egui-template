# Serverless & Desktop egui Template

[![CI & Test Suite](https://github.com/Spodeian/efficient-egui-template/actions/workflows/ci.yml/badge.svg)](https://github.com/Spodeian/efficient-egui-template/actions/workflows/ci.yml)
[![GitHub Pages](https://github.com/Spodeian/efficient-egui-template/actions/workflows/static.yml/badge.svg)](https://github.com/Spodeian/efficient-egui-template/actions/workflows/static.yml)
[![License: PolyForm Noncommercial 1.0.0](https://img.shields.io/badge/license-PolyForm%20Noncommercial%201.0.0-blue.svg)](LICENSE.md)
[![Rust: 2024 Edition](https://img.shields.io/badge/Rust-2024%20Edition-orange.svg)](https://www.rust-lang.org)
[![egui: 0.36](https://img.shields.io/badge/egui-0.36-blueviolet.svg)](https://github.com/emilk/egui)
[![Cloudflare Pages: v3](https://img.shields.io/badge/Cloudflare%20Pages-Build%20System%20v3-F38020.svg)](https://pages.cloudflare.com)

A production-ready, modular Rust & [`egui 0.36`](https://github.com/emilk/egui) / [`eframe 0.36`](https://docs.rs/eframe) template designed for high-performance **Serverless Web (WASM / Cloudflare Pages / PWA via Trunk)** and **Native Desktop (Windows, macOS, Linux via Winit)** applications.

Featuring a complete example application with a **collapsible top bar** and **Zen Mode**, **persistent multi-page routing** (`Dashboard`, `Analytics`, and `About` views), **`spodeian-parallel` (Rayon + WASM) & WebGPU WGSL compute readiness**, **interactive data management & SVG/HTML/share-link interchange**, and a **status footer**. See [`ARCHITECTURE.md`](ARCHITECTURE.md) for deep technical details.

---

## 🚀 Using this Template

### Option A: `cargo-generate` (Recommended)

Scaffold a new application directly with optional desktop, PWA, Cloudflare Pages, and Android/iOS module prompts (`cargo-generate.toml`):

```bash
cargo install cargo-generate
cargo generate --git https://github.com/Spodeian/efficient-egui-template --name my-app
cd my-app
```

Available `cargo-generate.toml` template flags (all default to `true`):
- `include_desktop`: Native desktop runner crate (`crates/desktop`)
- `include_pwa`: Progressive Web App manifest (`manifest.json`), service worker (`sw.js`), and offline registration
- `include_cloudflare_pages`: Cloudflare Pages security headers (`_headers`) and routing configuration
- `include_api` (asked when `include_cloudflare_pages` is on): `crates/api`, a JSON API served by the same Cloudflare Worker under `/api/*`
- `include_mobile`: Android/iOS support: the `android_main`/`ios_main` entry points in `crates/app`, the `android/` Gradle and `ios/` XcodeGen host projects, the `scripts/build-android.*` and `scripts/build-ios.*` scripts, the mobile toolchain targets and the `mobile.yml` CI check

> **License notice:** Generated projects inherit the template's PolyForm Noncommercial 1.0.0 (`LICENSE`) terms unless a separate commercial license is granted.

### Option B: GitHub Template

1. Click **"Use this template"** > **"Create a new repository"** on GitHub.
2. Clone your new repository locally:
   ```bash
   git clone https://github.com/your-username/your-app-name.git
   cd your-app-name
   ```
3. Follow the [Customizing for Your App](#-customizing-for-your-app) guide below to personalize the project name and metadata.

---

## 🏛️ Architectural Structure

The workspace is organized into four decoupled, single-responsibility crates, plus the optional `crates/api`:

```mermaid
graph TD
    Shared["crates/shared<br/>(Domain Models, JSON/CSV/BSON Serialization, Page Routing, State)"]
    App["crates/app<br/>(egui UI Components, Responsive Layout, Views, Theme, Storage)"]
    Desktop["crates/desktop<br/>(Native Desktop Executable via eframe / Winit) + mimalloc"]
    Web["crates/web<br/>(Static WebAssembly Entrypoint, PWA Service Worker, Trunk Assets)"]
    Api["crates/api (optional)<br/>(JSON API on the Cloudflare Worker, /api/*)"]
    Api --> Shared

    App --> Shared
    Desktop --> App
    Desktop --> Shared
    Web --> App
    Web --> Shared
```

- **[`crates/shared`](crates/shared)**: Core domain models, business logic, configuration (`ThemeMode`, `AppConfig`, `AppPage`, `AppState`), and interchange serialization (JSON, CSV, and compressed BSON import/export).
- **[`crates/app`](crates/app)**: Modular UI view controller and layout layer powered by `egui` & `eframe`. Contains responsive design helpers (`ScreenConstraints`), the light/dark theme engine, view components (`navbar`, `item_list`, `about`, `modals`), and persistent multi-tiered state management.
- **[`crates/desktop`](crates/desktop)**: Native runner configured with `tracing` logging and native window viewport settings.
- **[`crates/api`](crates/api)** (optional): a JSON API (`axum` on Cloudflare Workers via `workers-rs`). The Worker serves `crates/web/dist` as static files and runs Rust only for `/api/*`, so the app stays a static, offline-capable bundle while the API shares its origin with no CORS. Request and response types live in `shared::api`, so client and server cannot drift. Endpoints: `GET /api/health` and `POST /api/items/summary`; errors are RFC 9457 `application/problem+json`.
- **[`crates/web`](crates/web)**: WebAssembly client entrypoint with `wasm-bindgen`, WebRunner initialization, local PWA assets (`icon-192.png`, `icon-512.png`, `manifest.json`), Service Worker, and edge headers.

---

## ✨ Key Features

- **⚡ Dual-Target Desktop & Serverless Web**: Compile identical UI logic to desktop native executables (Windows, macOS, Linux) or static client-side WASM bundles for Cloudflare Pages and GitHub Pages.
- **🧭 Multi-Page Layout & Focus Modes**:
  - **Collapsible Navigation Bar**: Global branding, view switcher (`Dashboard`, `Analytics`, & `About`), visual theme picker, `Tools` overflow menu (Undo/Redo, Export/Import, Telemetry/Logs, Storage, Zen Mode), and inline status toasts.
  - **Dashboard Page**: Interactive item collection with real-time statistics, search & priority filtering, instant creation, and drag-and-drop `.json` / `.csv` / `.bson` file import.
  - **Analytics Page**: KPI `PerformanceMetricCard`s, colorblind-safe priority breakdown chart, and interactive 2D pan/zoom parametric signal explorer (`ParametricPreviewConfig`) with `.svg` and printable `.html` exports.
  - **About Page**: Architectural overview, embedded `ThemePickerWidget` & `AccessibilityPreferences` panel (`ColorblindMode`, reduced motion, large touch targets, UI scaling, dyslexia-friendly spacing), live runtime diagnostics, and keyboard shortcuts guide (`F11` Zen Mode, `Ctrl+K` Command Palette, `Ctrl+Shift+L` Share Link).
  - **Shared-Link Banner & Bottom Status Footer**: Non-destructive preview/restore banner for `#state=` shared URLs, live storage tier indicator, quick page navigation links, and licensing notice.
- **💾 Robust Multi-Tier State Persistence & Memory Protection**:
  - **In-Memory Tier (RAM)**: Native Rust struct representation for sub-microsecond latency, 0-allocation query paths, and 60-120 FPS rendering. Includes bounded capacity (`MEMORY_WORKING_SET_LIMIT` = 100 items) to prevent browser tab and process memory exhaustion (OOM).
  - **Browser (IndexedDB)**: the whole state is one IndexedDB record (`spodeian-cache` `IndexedDbStore`). It is read once at startup and written asynchronously, with a burst of changes coalesced into one write and unchanged states skipped, so the UI thread never blocks on storage. State from earlier versions in `localStorage` is migrated on first run.
  - **Desktop**: eframe's storage file, written on exit and every 30 seconds.
  - **Dual-Format Deserializer**: Attempts JSON deserialization first, seamlessly falling back to RON for backwards and forwards compatibility.
  - **Active State Persistence**: Dispatches immediate saves on user interactions (adds, toggles, deletions, resets, imports, theme changes) in addition to window close / `beforeunload` events.
  - **Storage Diagnostics Modal**: Live inspection of memory item count, capacity limits, active storage tier, and persistence status (persistent vs. ephemeral) with one-click permission requests (`StorageManager.persist()`).
- **📱 Responsive & Touch-Friendly UI**: Layout automatically adapts across widescreen desktop monitors, tablets, and constrained mobile portrait viewports with adaptive element sizing and soft-wrap line calculations.
- **🎨 Theme & Accessibility Engine**: Instant toggle via `ThemePickerWidget` between Charcoal Dark, Warm Light, High Contrast Dark, and High Contrast Light modes alongside `AccessibilityPreferences` (`ColorblindMode`, reduced motion, large touch targets, dyslexia-friendly spacing, `80%`–`150%` scaling) and `ReactiveFramePacer`. On the web, [`egui-web-accesskit`](https://github.com/Spodeian/egui-web-accesskit) mirrors egui's AccessKit tree into an HTML/ARIA overlay so screen readers can read and operate the canvas UI.
- **⌨️ Intuitive Keyboard Support**: Press `Enter` to submit items, `Ctrl+K` for Command Palette, `Ctrl+Z` / `Ctrl+Y` for Undo/Redo, `F11` for Zen Mode, `Ctrl+Shift+L` to copy a shareable `#state=` link, and `Escape` to close modals.
- **📦 Data Interchange, Drag-and-Drop & File Downloads**:
  - Export and import formatted **JSON**, RFC 4180-compliant **CSV**, compact **Compressed BSON** (Zlib-compressed binary), self-contained **SVG** charts, printable **HTML** reports, and compressed `#state=<base64url>` shareable URL hashes.
  - Built-in drag-and-drop file import (`.json`, `.csv`, `.bson`), clipboard feedback toast, and direct browser file download triggers (`trigger_text_download`, `trigger_binary_download`).
- **📶 Offline Progressive Web App (PWA)**:
  - Bundled local offline icons (192x192 and 512x512 maskable PNGs) meeting Lighthouse PWA installability requirements.
  - Hybrid service worker caching strategy (**Network-First** for `index.html` to guarantee atomic releases; **Cache-First** for immutable, content-hashed `.wasm`, `.js`, and `.css` assets) with offline fallback.
- **🛡️ SRI Minification Immunity**: Configured with `data-integrity="none"` in `index.html` to allow aggressive post-build asset minification (HTML, CSS, JS) without SRI hash mismatches or white screens.
- **🚀 Automated CI/CD & Deployment Pipelines**: Pre-configured for Cloudflare Pages Build System v3 (`deploy.sh`), GitHub Pages (`.github/workflows/static.yml`), and full CI test suite with WASM browser tests (`.github/workflows/ci.yml`).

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

### 1. Run Web App Locally (Trunk)
```bash
trunk serve
```
Open [http://localhost:8080](http://localhost:8080) in your browser. Live reloading is automatically enabled.

To run the release build and the API together, as deployed:
```bash
trunk build --release --public-url /
npx wrangler dev        # app + /api/* on http://localhost:8787
```

### 2. Run Native Desktop App
```bash
cargo run -p desktop
```

### 3. Run Test Suite
```bash
# Run all workspace tests (shared, app, web, desktop)
cargo test --workspace

# Or with cargo-nextest (faster, parallel execution)
cargo nextest run --workspace
```

### 4. Run WebAssembly Browser Tests
```bash
cargo test -p web --test wasm_tests --target wasm32-unknown-unknown
```

### 5. Run End-to-End Tests (Playwright)
```bash
cd e2e && npm ci && npx playwright install chromium && npx playwright test
```
Needs the release build in `crates/web/dist`. [TESTING.md](TESTING.md) describes each test layer and what belongs in it.

### 6. Run Static Analysis & Linter
```bash
cargo clippy --workspace --all-targets --all-features -- -D warnings
```

---

## 📦 Production Builds & Deployment

### Static Serverless WASM Bundle (Trunk)
```bash
trunk build --release
```
The optimized output assets (`index.html`, `.wasm`, `.js`, `.css`, `_headers`, `manifest.json`, `sw.js`) will be located in `crates/web/dist/`.

### Cloudflare Pages (Build System v3)

Deploy directly to Cloudflare Pages using the automated build script:

```bash
bash deploy.sh
```

#### Cloudflare Pages Dashboard Settings:
- **Build System Version**: `v3` (2024/2026 build image)
- **Framework Preset**: `None` (or `Custom`)
- **Build Command**: `bash deploy.sh`
- **Build Output Directory**: `crates/web/dist`
- **Environment Variables**:
  - `NODE_VERSION`: `24`
  - `RUST_VERSION`: `stable` (Optional if `rust-toolchain.toml` is present)
  - `CARGO_HOME`: `/opt/buildhome/.cargo`

#### Local Preview with Wrangler:
```bash
trunk build --release
npx wrangler pages dev crates/web/dist
```

### GitHub Pages Deployment

The repository includes a ready-to-use GitHub Actions workflow in [`.github/workflows/static.yml`](.github/workflows/static.yml) that builds, minifies, and deploys your WASM web application to GitHub Pages whenever changes are pushed to `main`.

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
2. **Define Domain Data**: Replace `Item` and `ItemCollection` in [`crates/shared/src/models.rs`](crates/shared/src/models.rs) with your application's domain models.
3. **Build Views & Components**: Add or update UI views in [`crates/app/src/components/`](crates/app/src/components/):
   - [`components/navbar.rs`](crates/app/src/components/navbar.rs): Collapsible header bar, navigation tabs, `Tools` overflow menu, and inline status toast.
   - [`components/item_list.rs`](crates/app/src/components/item_list.rs): Main content layout, input forms, and data cards.
   - [`components/analytics.rs`](crates/app/src/components/analytics.rs): KPI metrics, priority breakdown chart, and interactive 2D pan/zoom parametric signal explorer.
   - [`components/about.rs`](crates/app/src/components/about.rs): About page, `ThemePickerWidget`, `AccessibilityPreferences` controls, architecture details, and shortcuts.
   - [`components/modals.rs`](crates/app/src/components/modals.rs): Dialogs, multi-format import/export dialogs, and storage panels.
   - [`components/telemetry_viewer.rs`](crates/app/src/components/telemetry_viewer.rs): Telemetry KPIs and embedded `LogConsoleWidget`.
4. **Update PWA & SEO Tags**: Customize `title`, meta description, OpenGraph tags, and icons in [`crates/web/index.html`](crates/web/index.html) and [`crates/web/manifest.json`](crates/web/manifest.json).
5. **Add API endpoints** (projects with `crates/api`): put the request and response types in [`crates/shared/src/api.rs`](crates/shared/src/api.rs), so the client and the server share them; add the handler and its route in [`crates/api/src/lib.rs`](crates/api/src/lib.rs), returning `ApiError` for failures so every error is an RFC 9457 problem; then add its cases to [`crates/api/tests/api_tests.rs`](crates/api/tests/api_tests.rs). Storage (KV, D1, R2) is a binding in `wrangler.toml`, read from `env` in `crates/api/src/worker.rs` and passed to the router as state, so the routes stay testable without Cloudflare.

---

## ⚖️ Spodeian Template Family & Starter Comparison

### Choosing a Spodeian Template

| Template | Best For | Architecture | Compute, GPU & Native Target |
|---|---|---|---|
| **`efficient-egui-template`** *(this repo)* | Custom 2D/3D viewports, CAD/science/audio GUIs, single-binary apps | 4 crates (`shared`, `app`, `desktop`, `web`) + `spodeian-ui` | `wgpu` (default) / `glow`, native `winit` + `mimalloc`, `spodeian-parallel` (Rayon/WASM), WGSL shader ready |
| **`efficient-leptos-template`** | Hybrid websites + native desktop/mobile apps sharing one DOM UI | 5 crates (`shared`, `app`, `web`, `ssg`, `desktop`) | Static SSR + WASM `hydrate` + Tauri v2 `csr` + native Rayon IPC commands + WGSL shader ready |
| **`efficient-leptos-template`**, edge mode (`include_desktop=false`) | Pure zero-backend edge websites, SEO content, PWAs | 4 crates (`shared`, `app`, `web`, `ssg`) — zero desktop deps | Static SSR + WASM `hydrate` only, JSON-LD, `sitemap.xml`, Rayon SSR / SIMD128 WASM |

### vs. Generic `eframe` Starters

| Capability | `efficient-egui-template` | `emilk/eframe_template` | Bare `eframe` App |
|---|---|---|---|
| **Crate Architecture** | Modular 4-crate workspace (`shared`, `app`, `desktop`, `web`) + `spodeian-core` v3.0 primitives | Single crate (`src/lib.rs`, `src/app.rs`, `src/main.rs`) | Single binary crate |
| **Compute & Rendering (`rayon` / `wgpu`)** | `spodeian-parallel` (Rayon desktop / SIMD128 WASM), `wgpu` (default) + `glow` fallback (`active_renderer_label()`), bundled WGSL shader | Basic `eframe` loop | Manual implementation |
| **Command Palette & Undo/Redo** | Built-in `CommandPaletteWidget`, shortcut conflict detector (`detect_shortcut_conflicts`), & `UndoStack` (`spodeian-ui`) | Manual implementation | Manual implementation |
| **Persistence & Migration** | Versioned `AppState` envelopes (`schema_version`), JSON/Compressed BSON/CSV (`spodeian-export`), multi-tier fallback (`spodeian-persist`) | Basic `eframe::get_value` / `set_value` | Manual implementation |
| **PWA & Cloudflare Pages** | Included `manifest.json`, cache-versioned `sw.js` (`spodeian-web-utils`), `_headers` | Minimal service worker | None |
| **Accessibility & Recovery** | Dark / Light / High-Contrast themes (`spodeian-tokens`), dyslexia-friendly mode, screen readers on the web (`egui-web-accesskit`), recoverable error/panic boundary | Default egui style | Default egui style |
| **Testing & Scaffolding** | 34 host unit/integration/`proptest` suites + Criterion benches + runnable examples + `cargo-generate.toml` + `wasm32` browser tests | Minimal starter tests | None |

---

## 🔄 Upgrading from 0.1.x

When rebasing an existing project onto `0.2.0` (see [`CHANGELOG.md`](./CHANGELOG.md)):

1. **Workspace `spodeian-core` Dependencies:** Shared UI, persistence, export, telemetry, tokens, and web helpers now resolve through `spodeian-core` (`spodeian-ui`, `spodeian-persist`, `spodeian-export`, `spodeian-telemetry`, `spodeian-tokens`, `spodeian-web-utils`).
2. **Versioned State & Migration (`shared::AppState`):** `AppState` now tracks `schema_version` (`CURRENT_SCHEMA_VERSION`) and automatically upgrades legacy 0.1.x snapshots when loaded from storage, JSON, or compressed BSON.
3. **Command Palette & Shortcuts (`app`):** Action navigation, theme cycling, accessibility toggles, and data exports are registered via `default_template_commands()` and `CommandPaletteWidget`, backed by `UndoStack` and `detect_shortcut_conflicts()`.
4. **Recoverable Panic/Error Overlay:** `TemplateApp` surfaces storage quota/fallback warnings and recoverable runtime errors in-UI instead of crashing silently.

---

## 🧪 Testing & Quality Assurance

[TESTING.md](TESTING.md) lists every test layer (unit and property, app, API, browser, end-to-end, benchmarks), what each one proves and how to run it. CI runs all of them on every push and pull request (benchmarks are compiled there, not timed).

---

## 📄 License

Licensed under the [PolyForm Noncommercial License 1.0.0](LICENSE.md). You may use,
change and share this software for any noncommercial purpose. For a
commercial license, contact [Spodeian](https://github.com/Spodeian). Earlier
releases keep the license they were published under.

Projects generated from this template inherit the PolyForm Noncommercial
License unless Spodeian grants otherwise.
