# StoryWriter

StoryWriter is a local-first desktop writing app for drafting manuscripts,
managing worldbuilding documents, reviewing AI-assisted edits, and running
continuity-oriented writing workflows. It is built with Tauri, React,
TypeScript, Rust, CodeMirror, and local project files.

See [installation and upgrade guidance](docs/desktop-distribution.md) before testing a local package.

The app is currently a `0.1.0` preview. Core writing and project workflows are
local by default. AI features are optional and use user-configured
OpenAI-compatible model endpoints.

## Experimental Status

StoryWriter is very experimental. Features may be incomplete, buggy, behave
unexpectedly, or crash. Back up writing projects before using the app for
important work, and treat AI-assisted edits as suggestions that require author
review.

See [current workflow limits](docs/functional-limitations.md) before choosing a backup, review or publishing workflow.

## Features

- Local project folders using standard Markdown, JSON, and JSONL files.
- Story, chapter, manuscript, and worldbuilding document workflows.
- [Workspace navigation](docs/author-workflows.md#working-across-panels), keyboard search, private draft safeguards and saved reading positions.
- [Narrative planning](docs/author-workflows.md#plan-a-story) with storyboards, plots, character arcs, promise tracking, relationship history and reader disclosures.
- [Editorial review](docs/author-workflows.md#review-a-manuscript) with private tasks, manuscript milestones, reader comments and publication checks.
- Formatted Markdown editing with source-mode escape hatch.
- Multiple document tabs, dirty-state tracking, save prompts, and restore
  behavior.
- [Verified daily and manual backups and reviewed merges](docs/author-workflows.md#saving-and-recovering-work).
- [Offline passage search and source review](docs/author-workflows.md#find-evidence) across chapters, world entries, facts and timeline events.
- Author-reviewed world facts, character knowledge by year, relationships, causes and reversible world-entry history.
- [Exact wording and optional offline meaning search](docs/author-workflows.md#find-evidence). Run `npm run model:semantic:install` once to install the pinned English search model outside the repository. Verify it offline with `npm run model:semantic:check`.
- Reviewable inline diffs for AI-assisted edits.
- Optional AI assistant, rewrite, continuity, and context workflows.
- Model profile management for local or hosted OpenAI-compatible endpoints.
- [Check or run a local llama.cpp server](docs/model-profiles.md#start-and-stop-from-the-repository) with separately installed weights.
- [Compile a reading copy](docs/author-workflows.md#compile-a-manuscript) as Markdown, plain text, DOCX, EPUB or PDF.
- [Review imports and export editable sources](docs/author-workflows.md#exchange-editable-files), with recovery for interrupted imports.
- Desktop packaging through Tauri.

## Tech Stack

- Frontend: React 19, TypeScript, Vite, Zustand, CodeMirror 6.
- Desktop shell: Tauri 2.
- Backend: Rust, serde, rusqlite, reqwest, imara-diff.
- Tests: Vitest, React Testing Library, Playwright, Cargo tests.

## Requirements

- Node.js 22.14 and npm, and Rust 1.99 with Cargo are the validation baseline.
- Windows builds need the MSVC C++ tools, Windows SDK and WebView2 runtime.
- Platform prerequisites for Tauri 2.

On Debian or Ubuntu based Linux systems, Tauri builds usually need WebKitGTK and
system build libraries. A typical setup is:

```sh
sudo apt update
sudo apt install -y \
  build-essential pkg-config libdbus-1-dev patchelf dpkg-dev fakeroot xdg-utils \
  curl \
  file \
  libayatana-appindicator3-dev \
  librsvg2-dev \
  libssl-dev \
  libwebkit2gtk-4.1-dev \
  libxdo-dev \
  wget
```

Windows and macOS package builds should be run on the target operating system
with the matching Tauri prerequisites installed.

## Install

```sh
npm ci
cargo fetch --locked --manifest-path src-tauri/Cargo.toml
npx playwright install chromium
```

## Development

Run only the Vite frontend:

```sh
npm run dev
```

Run the desktop app with the Tauri shell:

```sh
npm run tauri dev
```

The Tauri dev command starts Vite through the configured `beforeDevCommand` and
opens the desktop app.

## Validation

Run the normal release gate:

```sh
npm run test:release
```

This runs:

- Desktop identity, lockfile and packaging checks.
- ESLint.
- Vitest unit and integration tests.
- TypeScript and Vite production build.
- Non-stress Rust backend tests.
- Offline AI harness checks.

`npm run test:full` adds the full native suite, performance checks and
browser smoke tests against Vite with a simulated desktop bridge. Use
`PLAYWRIGHT_CHROMIUM_EXECUTABLE_PATH` for an existing local Chrome installation.
Desktop packaging and native launch are separate checks.

Run the full local suite:

```sh
npm run test:full
```

Useful targeted commands:

```sh
npm run lint
npm run test:unit
npm run test:tauri:core
npm run test:e2e:smoke
npm run test:a11y
npm run test:harness
npm run test:perf
npm run bench:editor
```

`npm run bench:editor` builds a production preview on port 14345 and runs three repetitions in Chromium with an offline desktop bridge. The opening test holds 79 reads until the first keystroke lands, then measures when all 80 tabs appear. Typing tests measure 100 keys in the original 50,000 and 200,000 word cases and 30 keys in each additional start/end, LF/CRLF and dense-alias case. Output includes p50, p95, maximum time to the second animation frame and the first-frame and long-task timings for the slowest sample. Close other heavy workloads first. See the [performance audit](docs/performance-and-scalability-audit.md) for the original method and limits.

`npm run build` may emit a Vite large-chunk warning for the main app bundle.
That warning is currently tracked as a follow-up and does not mean the build
failed.

## Build

Build production frontend assets:

```sh
npm run build
```

The built web assets are written to `dist/`.

## Build Desktop Packages

From the host OS, build a local, unsigned preview using the default Cargo target directory.

```sh
npm run desktop:package
npm run desktop:verify
```

Windows produces a per-user NSIS setup executable under
`src-tauri/target/release/bundle/nsis/`. Linux produces a Debian package
under `src-tauri/target/release/bundle/deb/`. Each directory gets a local
`release-manifest.json` with the package and executable checksums.
The executable keeps its original name, `storytelling-ai-canvas`.

Read [Installation, updates and distribution](docs/desktop-distribution.md)
for requirements, data locations, signing limits and the installed-app checks.
macOS packaging is outside this preview validation.

## Project Layout

```text
src/
  app/                 App shell, theme, and top-level UI composition
  features/            Feature modules for editor, world, AI, search, settings
  shared/              Shared components, API helpers, and editor components

src-tauri/
  prompts/             Prompt and instruction templates
  src/                 Tauri commands and Rust services
  tests/               Backend and command-contract tests

tests/
  e2e/                 Playwright smoke tests
  integration/         React integration tests
  fixtures/            Test fixtures that are safe to commit

docs/                  Operator and user-facing technical guides
```

## Local Project Data

StoryWriter projects are ordinary local folders. Canonical content is stored in
standard files:

- Markdown for manuscripts and worldbuilding prose.
- JSON for project metadata, story metadata, categories, and entries.
- JSONL for append-style records such as revisions or traces where applicable.

SQLite may be used for rebuildable indexes and caches, but it is not the
canonical source of user content.

## AI Model Endpoints

AI workflows are optional. Configure model profiles in the app with a local or
hosted OpenAI-compatible chat completions endpoint.

Guidelines:

- Use local endpoints when possible for privacy and offline-friendly workflows.
- Validate model profiles before relying on them.
- Treat live model quality as model-dependent.
- Keep manual live-model outputs outside tracked project files.

## Files Not To Commit

Do not commit local manual-test artifacts or generated outputs:

- local scratch projects
- manual model outputs
- screenshots
- `dist/`
- `test-results/`
- `playwright-report/`
- generated model traces or one-off harness outputs

## License

Apache-2.0. See [LICENSE](LICENSE).

## More Documentation

- `docs/author-workflows.md`
- `docs/model-profiles.md`
- `docs/model-harness-troubleshooting.md`
- `docs/project-format.md`
- `docs/stress-harness.md`
