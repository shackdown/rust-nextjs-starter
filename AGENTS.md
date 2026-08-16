# AGENTS.md

Guidance for AI coding agents working in this repository.

## Project overview

A minimal full-stack starter: a Rust API + background worker, and a Next.js
frontend. It's an early-stage template — no database, auth, or tests are
wired up yet. Business logic should live in Rust, never in the frontend.

## Repository layout

```text
.
├── apps/
│   └── web/              # Next.js (App Router) frontend, Tailwind CSS
├── crates/
│   ├── api/               # Axum HTTP API (bin: api) — listens on 127.0.0.1:3001
│   ├── core/               # Shared domain types and business rules (lib: starter_core)
│   └── worker/            # Background jobs / scheduled work (bin: worker)
├── infra/                 # Deployment and infrastructure config (currently empty)
├── Cargo.toml              # Rust workspace manifest
└── .env.example             # Environment variable template — copy to .env
```

Note the crate/package name mismatch: the `core` crate's Cargo package name
is `core`, but its library name is `starter_core` (see `crates/core/Cargo.toml`
`[lib] name = "starter_core"`). Other crates depend on it as
`starter_core = { package = "core", path = "../core" }` and `use starter_core::...`.

## Design principles

- Keep business rules in `crates/core`, shared by `api` and `worker`.
- Keep secrets and third-party API calls in Rust, never in the browser.
- Next.js is for the UI only — no server-side business logic in the frontend.
- Add infrastructure config under `infra/` as deployment needs become concrete.

## Setup

```bash
pnpm --dir apps/web install
```

pnpm blocks build scripts for native dependencies (e.g. `sharp`) by default,
printing `ERR_PNPM_IGNORED_BUILDS`. This does not block install or dev/build —
approve them interactively when needed with:

```bash
pnpm --dir apps/web approve-builds
```

This command is interactive and cannot be run non-interactively/by an agent;
a human must run it in a terminal.

## Build, run, and test commands

Rust (from repo root, workspace-aware):

```bash
cargo check --workspace       # type-check every crate
cargo build --workspace       # build every crate
cargo test --workspace        # run tests (none exist yet)
cargo run -p api               # run the API on http://127.0.0.1:3001
cargo run -p worker             # run the background worker
cargo fmt --all                 # format Rust code
cargo clippy --workspace --all-targets   # lint Rust code
```

Frontend (from repo root, via pnpm `--dir`, or `cd apps/web` first):

```bash
pnpm --dir apps/web dev          # dev server on http://localhost:3000
pnpm --dir apps/web build         # production build
pnpm --dir apps/web start          # run production build
pnpm --dir apps/web lint            # eslint (flat config, next/core-web-vitals + next/typescript)
```

There is no root-level task runner — always target `apps/web` explicitly with
`pnpm --dir apps/web <script>`, or `cd apps/web` first.

## Conventions

- Rust edition 2024, minimum Rust version 1.85. Shared dependency versions
  are pinned once in the root `Cargo.toml` under `[workspace.dependencies]`;
  crate manifests should reference them with `<dep>.workspace = true` rather
  than repeating version numbers.
- Frontend: TypeScript, App Router, Tailwind CSS v4 (via `@tailwindcss/postcss`).
- No test suite exists yet in either stack — when adding functionality that
  warrants tests, colocate Rust tests with `#[cfg(test)]` modules in the
  relevant crate, and check `apps/web/package.json` before assuming a
  frontend test runner is available (none is currently configured).

## Verifying changes

Before considering a change complete, run the relevant subset of:

```bash
cargo check --workspace
cargo clippy --workspace --all-targets
cargo fmt --all -- --check
pnpm --dir apps/web lint
pnpm --dir apps/web build
```

## Environment variables

Copy `.env.example` to `.env` and fill in values as needed. No variables are
currently required by the template itself — add new ones to `.env.example`
whenever a real one is introduced, keeping secrets out of the frontend.
