# Contributing

Thanks for helping improve StoryWriter. The project is still experimental, so
small, focused changes with clear testing notes are the easiest to review.

## Development Setup

Install the standard project dependencies:

```sh
npm ci
cargo fetch --locked --manifest-path src-tauri/Cargo.toml
npx playwright install chromium
```

Run the desktop app during development:

```sh
npm run tauri dev
```

Run the frontend-only Vite server when a change does not need the Tauri shell:

```sh
npm run dev
```

You will also need the Rust toolchain and the platform prerequisites for Tauri 2. See the README for operating-system package guidance.

## Before Opening A Pull Request

Use the smallest validation set that covers the change:

```sh
npm run test:unit
npm run test:tauri:core
```

For broader changes, run:

```sh
npm run test:release
```

For changes to packaging, use the [native release checks](docs/desktop-distribution.md) on the target host.

For desktop workflow changes, run the relevant app manually and include what
you tested in the pull request description.

## Pull Request Guidelines

- Keep changes focused on one behavior or bug whenever possible.
- Preserve the existing UI language, density, and interaction patterns unless
  the pull request is specifically about redesigning that surface.
- Include tests for project-format, command-contract, editor, or AI-harness
  behavior when the change touches those areas.
- Do not silently overwrite user content. AI-generated edits must remain
  reviewable before they are applied.
- Prefer local-first behavior. Core writing, project management, search,
  settings, import, and export should not require a model endpoint.
- Document manual testing for UI, packaging, or live-model behavior that cannot
  be covered reliably by automated tests.

## AI Coding Tools

AI coding tools are allowed. The human contributor remains responsible for the
change.

- Review, understand, and verify all AI-generated code before opening a pull
  request.
- Do not submit code that you cannot explain or maintain.
- In the pull request description, list the AI coding tool or tools used and
  the model or models used for the code changes.
- Note any parts of the change that were manually rewritten after model
  generation.

## AI Workflow Contributions

AI features are endpoint-dependent and model-dependent. Contributions should
keep prompts and response handling provider-neutral where practical.

- Automated tests should use deterministic fixtures or mocked responses.
- Do not require a live model endpoint for normal test runs.
- Treat model outputs as untrusted data and validate them before applying any
  suggested edit.
- Keep long-running harness traces and live model outputs out of commits.

## Files To Leave Out Of Commits

Do not commit local manual-test artifacts or generated outputs, including:

- scratch writing projects
- model responses and one-off harness outputs
- screenshots used only for local debugging
- `dist/`
- `test-results/`
- `playwright-report/`
- local cache, agent, or editor state folders

## Code Style

Use the existing TypeScript, React, Rust, and CSS patterns in the surrounding
files. Run formatting or lint checks when touching code:

```sh
npm run lint
npm run test:unit
```

If a check is not relevant or cannot be run in your environment, call that out
in the pull request notes.
