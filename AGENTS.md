# AGENTS.md — Developer & Agent Guidelines for SocialCount

Welcome! This document provides complete context, architectural guidelines, code standards, and operational workflows for SocialCount. If you are an AI agent, developer, or automated tool running on a fresh environment without prior memory, read and follow this document strictly.

---

## 1. Project Overview & Ownership

- **Project**: SocialCount
- **Description**: Real-time desktop YouTube channel statistics tracker (subscribers, views, videos, likes, and comments) with SQLite caching, optional YouTube Data API v3 with scraping fallback, transparency, always-on-top, delta tracking, and normal/compact/minimal widget modes.
- **Author**: Matteo Baccan
- **Repository**: [https://github.com/matteobaccan/SocialCount](https://github.com/matteobaccan/SocialCount)
- **Documentation / Website**: [https://matteobaccan.github.io/SocialCount/](https://matteobaccan.github.io/SocialCount/)
- **License**: MIT License ([LICENSE](LICENSE))

### Mandatory File Header
Every Rust source file (`src/**/*.rs`, `examples/**/*.rs`) **MUST** start with the following header:

```rust
// SocialCount - Real-time YouTube Channel Statistics
// by Matteo Baccan
// https://github.com/matteobaccan/SocialCount
```

### Strict Editorial Constraints
- **NO AI or Assistant References**: Never mention AI, LLMs, prompts, or automated assistants in commits, PR descriptions, issues, documentation, code comments, or tool outputs. All changes must read as professional human contributions by or on behalf of Matteo Baccan.
- **Language**: All code comments, documentation, commit messages, and PRs must be written in **English**.
- **No Textual Emojis**: Do not use textual Unicode emojis (such as 🚀, ⚙️, 🌓, ⚠️, 🗑️) in markdown documentation, web pages, or UI labels. Use scalable SVG vector icons (`assets/icons/`) or custom vector drawing routines (`src/icons.rs`).

---

## 2. Technology Stack & Architecture

- **Language**: Rust (2021 edition)
- **GUI Framework**: `eframe` / `egui` (native desktop windowing and immediate-mode GUI) and `egui_extras` (image loaders)
- **HTTP Client**: `reqwest` (with `blocking` and `rustls-tls` features)
- **Database**: `rusqlite` (bundled SQLite for channel and video caching)
- **Data Serialization**: `serde`, `serde_json`, `toml`
- **System & Build**: `open` (opening URLs and exported files), `winres` (Windows executable icon embedding)
- **Asset Rendering**: `ab_glyph`, `image`

### Directory Layout

```
.
├── .github/
│   └── workflows/
│       ├── build.yml         # CI check: formats, clippy, unit tests across OS targets
│       ├── pages.yml         # Continuous deployment for docs/ to GitHub Pages
│       └── release.yml       # Automated tag creation and multi-platform release (manual run or v* tag push)
├── assets/
│   ├── icons/                # Vector SVG icons used across documentation and web pages
│   └── ...                   # Application logos, banners, and preview screenshots
├── docs/                     # Static site for GitHub Pages (https://matteobaccan.github.io/SocialCount/)
│   ├── index.html            # Main English documentation site
│   └── assets/               # Synchronized copies of web icons and preview assets
├── examples/
│   └── generate_assets.rs    # Standalone generator to render official logos, banners, screenshots
├── src/
│   ├── main.rs               # Application entry point and viewport configuration
│   ├── app.rs                # Main egui application: UI rendering, normal/compact/minimal states, details & CSV export, delta indicators
│   ├── config.rs             # Configuration parser (channels.toml, secrets.toml) and API key resolution
│   ├── db.rs                 # Embedded SQLite cache for channels and videos
│   ├── icons.rs              # Pure vector icon renderers (YouTube badge, metrics, moon, gear, window controls)
│   ├── update.rs             # GitHub Releases update checker
│   └── youtube.rs            # YouTube Data API v3 client, public HTML scraper fallback, and retry logic
├── build.rs                  # Windows build script to embed icon resources
├── channels.toml             # Default channel list and settings template for the application
├── Cargo.toml                # Package metadata, dependencies, and edition settings
├── renovate.json             # Renovate dependency update configuration
└── .imgbotconfig             # Configuration excluding ImgBot ("schedule": "never", "ignoredFiles": ["*"])
```

---

## 3. Core Behavioral Specifications

1. **Stat Delta Tracking**:
   - The application tracks 5 configurable metrics: subscribers, views, videos, likes, and comments.
   - It records baseline values read at launch time and displays runtime variations with a badge/delta indicator (`+X` or `-X`) and visual markers next to the statistic.
   - In the Details view, per-video `+N` indicators highlight changes since launch; double-clicking a channel counter acknowledges changes and clears the indicators.
2. **Data Fetching, Caching & Retry Handling**:
   - Supports optional YouTube Data API v3 (API key resolved in priority order: `YOUTUBE_API_KEY` environment variable, `secrets.toml`, `channels.toml`) with embedded SQLite (`socialcount.db`) tiered caching and automatic public HTML scraping fallback.
   - If a channel statistics fetch fails or returns `N/D`, the scraper automatically retries fetching that channel after **1 minute** instead of waiting for the full standard refresh cycle.
3. **Window Modes**:
   - **Normal Mode**: Detailed multi-channel list with title bar, settings gear, compact toggle, transparency slider, and details modal with CSV export.
   - **Compact Widget Mode** (toggle button or `compact_mode = true`): Frameless, auto-sized overlay with always-on-top support and draggable surface showing every channel and visible counter.
   - **Minimal Title-Only Mode** (double-click title bar): Collapses to the title bar only, displaying the YouTube icon, application name, and a blinking speech bubble when new comments arrive.
4. **Update Checking**:
   - Checks GitHub Releases on launch via `src/update.rs` (can be disabled with `check_updates = false` in `channels.toml`) and displays a clickable download notice in the footer when a newer version is available.

---

## 4. Development & Quality Assurance

Before submitting any commit or PR, verify that all quality gates pass:

```powershell
# 1. Run unit tests
cargo test

# 2. Strict linter check (zero warnings allowed)
cargo clippy --all-targets -- -D warnings

# 3. Code formatting
cargo fmt --check
```

### Regenerating Media Assets
When modifying visual UI, themes, or layouts, regenerate image assets using:
```powershell
cargo run --example generate_assets
```
Ensure newly generated images in `assets/` are synchronized with `docs/assets/` if they are referenced on the website.

---

## 5. Release Workflow (Automated)

Releases are fully automated via GitHub Actions ([`.github/workflows/release.yml`](.github/workflows/release.yml)). The workflow builds cross-platform release binaries for:
- Windows x64 (`socialcount-windows-x64-vX.Y.Z.zip`)
- Linux x64 (`socialcount-linux-x64-vX.Y.Z.tar.gz`)
- macOS Apple Silicon ARM64 (`socialcount-macos-arm64-vX.Y.Z.tar.gz`)
- macOS Intel x64 (`socialcount-macos-x64-vX.Y.Z.tar.gz`)

### Step-by-Step Release Procedure

To perform a new release (e.g., `1.1.0`):

1. **Update version in `Cargo.toml`**:
   ```toml
   [package]
   name = "socialcount"
   version = "1.1.0"
   ```
2. **Verify tests and linter**:
   ```powershell
   cargo test
   cargo clippy --all-targets -- -D warnings
   ```
3. **Commit the version update**:
   ```powershell
   git commit -am "Release 1.1.0"
   ```
4. **Push the commit to `main`**:
   ```powershell
   git push origin main
   ```
5. **Start the Release workflow** on the `main` branch, leaving the `tag` input empty:
   ```powershell
   gh workflow run Release --ref main
   ```
   The workflow creates the annotated tag `vX.Y.Z` from the version in `Cargo.toml` and publishes the release. It can also be started from the GitHub web UI (Actions > Release > Run workflow).

   *Alternative: create and push the tag manually (`git tag -a v1.1.0 -m "Release v1.1.0"` then `git push origin v1.1.0`); the tag push starts the same workflow. The tag must start with `v` and match the exact version in `Cargo.toml`.*
6. **Verify the workflow execution**:
   ```powershell
   gh run list --workflow Release --limit 1
   ```
   GitHub Actions will automatically verify version matching, compile on all runners, compute SHA-256 checksums, and publish the release with assets attached.

---

## 6. GitHub Pages Deployment

The documentation site in `docs/` is automatically deployed to [matteobaccan.github.io/SocialCount](https://matteobaccan.github.io/SocialCount/) via [`.github/workflows/pages.yml`](.github/workflows/pages.yml) on every push to the `main` branch.
- Keep `docs/index.html` updated with new features, shortcuts, and configuration options.
- Maintain TOML syntax highlighting using `<pre class="code-block"><code>...</code></pre>` with `white-space: pre;`.
