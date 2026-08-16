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

## Using this template

This repository is a GitHub template — use it as the starting point for a new project instead of forking it.

**Option A: GitHub UI**

Click **Use this template** → **Create a new repository** on the [repository page](https://github.com/shackdown/rust-nextjs-starter), then clone your new repo.

**Option B: GitHub CLI**

```bash
gh repo create my-new-project --template shackdown/rust-nextjs-starter --public --clone
cd my-new-project
```

After creating your project, personalize it:

- Update the package name in `README.md` and `repository` in `Cargo.toml`.
- Rename the crates (`crates/api`, `crates/core`, `crates/worker`) and the `web` package in `apps/web/package.json` if you want project-specific names.
- Update `LICENSE` with your own copyright holder if you're not using MIT/keeping the original author.
- Fill in `.env.example` as you introduce real environment variables, then copy it to `.env`.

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
