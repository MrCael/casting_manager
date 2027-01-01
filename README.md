# Casting Manager

A browser-based tool that helps a dance director cast dancers and order a show.
A Rust SAT/MaxSAT solver compiled to WebAssembly runs entirely in the browser.

See [stack.md](stack.md), [constraints.md](constraints.md), and [roadmap.md](roadmap.md).

## Development

### Requirements

- Node 22+
- pnpm 12
- Rust, installed with [rustup](https://rustup.rs) (the version is pinned in [solver/rust-toolchain.toml](solver/rust-toolchain.toml))
- [wasm-pack](https://github.com/wasm-bindgen/wasm-pack)

### First-time setup

```bash
pnpm install
pnpm build:wasm
pnpm --filter @casting-manager/web exec playwright install chromium
```

### Running the app

```bash
pnpm dev     # start the dev server at http://localhost:5173/casting_manager/
pnpm build   # build the WASM package and the production site (web/dist)
```

After changing Rust code, run `pnpm build:wasm` again so the web app picks it up.

### Checks

CI runs all of these on every pull request.

TypeScript, from the repo root:

```bash
pnpm format:check   # Prettier (fix with `pnpm format`)
pnpm lint           # ESLint
pnpm typecheck      # TypeScript
pnpm test           # Vitest unit tests
pnpm test:e2e       # Playwright smoke test, against a production build
```

Rust, from `solver/`:

```bash
cargo fmt --check                           # rustfmt (fix with `cargo fmt`)
cargo clippy --all-targets -- -D warnings   # Clippy
cargo test                                  # unit tests and proptests
```

`cargo test` also regenerates the TypeScript types in `shared/src/generated/`. Commit any changes it makes there, because CI fails if they are out of date.
