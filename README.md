# Rust + Next.js Starter

A minimal, open-source full-stack starter with a Rust API, a background worker, and a Next.js frontend.

## Stack

- **Rust**: API and background worker
- **Axum**: HTTP routing
- **Next.js**: App Router frontend
- **Tailwind CSS**: frontend styling
- **PostgreSQL**: recommended production database (not configured in this initial template)

## Repository layout

```text
.
├── apps/
│   └── web/              # Next.js frontend
├── crates/
│   ├── api/              # Rust HTTP API
│   ├── core/             # Shared domain types and business rules
│   └── worker/           # Background jobs and scheduled work
├── infra/                # Deployment and infrastructure configuration
├── Cargo.toml            # Rust workspace manifest
└── .env.example          # Environment variable template
```

## Prerequisites

- Rust 1.85 or newer
- Node.js 20.9 or newer
- pnpm 10 or newer

## Quick start

Install frontend dependencies:

```bash
pnpm --dir apps/web install
```

pnpm blocks build scripts for native dependencies (e.g. `sharp`) by default.
Approve them once with:

```bash
pnpm --dir apps/web approve-builds
```

Run the API:

```bash
cargo run -p api
```

The health endpoint is available at <http://127.0.0.1:3001/health>.

In a second terminal, run the frontend:

```bash
pnpm --dir apps/web dev
```

Open <http://localhost:3000>.

## Development commands

```bash
# Check every Rust crate
cargo check --workspace

# Run the worker
cargo run -p worker

# Lint the frontend
pnpm --dir apps/web lint

# Create a production frontend build
pnpm --dir apps/web build
```

## Design principles

- Keep business rules in `crates/core`.
- Keep secrets and third-party API calls in Rust, never in the browser.
- Use Next.js for the user interface only.
- Add infrastructure configuration under `infra/` as deployment needs become clear.

## License

MIT — see [LICENSE](LICENSE).
