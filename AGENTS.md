# Agent Notes

This repository is a Tauri 2 desktop application with a React 19 and TypeScript
frontend, a Rust backend, and local project files as the source of truth.

## Context To Read First

- `README.md` for setup, validation, build, and packaging commands.
- `docs/` for project-format, model-profile, author-workflow, and harness
  operator guidance.

## Working Rules

- Preserve the current UI design and improve behavior in place.
- Do not reintroduce placeholder project data, sample lore, or `src/new-ui`.
- Keep user content local. Canonical project data lives in Markdown, JSON, and
  JSONL files; SQLite may only be used for rebuildable caches and indexes.
- AI output must stay reviewable. Do not silently overwrite manuscript or
  worldbuilding content with model output.
- Automated tests must not rely on local scratch projects, manual model
  outputs, screenshots, live model endpoints, or other local-only artifacts.
- Do not commit local scratch projects, manual model outputs, screenshots,
  `dist/`, `test-results/`, `playwright-report/`, or generated trace/output
  folders.
- Keep project file format version at `1.0.0` unless a deliberate migration is
  implemented.
- Keep React TypeScript, Rust, and test code documented for human maintainers.
  Every source and test file should start with a file-level comment explaining
  the file's responsibility. Exported functions, components, hooks, types, Rust
  items, and meaningful private helpers should have declaration-level comments
  explaining what they do and when they are used. Add inline comments around
  non-obvious control flow, persistence or project-format assumptions,
  AI/model-review boundaries, concurrency or global state, and test intent.
  Comments must be accurate developer comments, not generated labels or prefixes
  such as "StoryWriter comment", "Implementation note", or "Test note"; avoid
  tautological comments that only repeat an identifier name.

## Common Commands

Install dependencies:

```sh
npm install
```

Run the web dev server:

```sh
npm run dev
```

Run the desktop app in development:

```sh
npm run tauri dev
```

Run the release gate:

```sh
npm run test:release
```

Run the full local suite:

```sh
npm run test:full
```

Build frontend assets:

```sh
npm run build
```

Build desktop packages:

```sh
npm run tauri build
```

Windows targets per-user NSIS and Linux targets Debian packages. Use
`npm run desktop:package` for a checked unsigned preview under
`src-tauri/target/release/bundle/`. See `docs/desktop-distribution.md` for
verification and installed-app checks.

## Validation Expectations

- Use `npm run lint` for TypeScript and React linting.
- Use `npm run test:unit` for Vitest unit and integration tests.
- Use `npm run test:tauri:core` for non-stress Rust backend tests.
- Use `npm run test:e2e:smoke` when touching shell, editor, command palette,
  accessibility, responsive layout, or primary navigation.
- Use `npm run test:harness` or `npm run test:perf` only when touching the model
  harness, stress runner, search, context assembly, project IO, or performance
  sensitive code.
- Live model testing is manual and optional. Ask the user for the
  OpenAI-compatible endpoint URL before running it. Keep live outputs outside
  tracked files.
