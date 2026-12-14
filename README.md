# Casting Manager

A browser-based tool that helps a dance director cast dancers and order a show.
A Rust SAT/MaxSAT solver compiled to WebAssembly runs entirely in the browser.

See [stack.md](stack.md), [constraints.md](constraints.md), and [roadmap.md](roadmap.md).

## Development

Requires Node 22+, pnpm 12, Rust (via rustup; the version is pinned in solver/rust-toolchain.toml), and wasm-pack.

    pnpm:
    pnpm install
    pnpm build:wasm
    pnpm format:check
    pnpm lint
    pnpm typecheck
    pnpm test

    Rust:
    cd solver
    cargo fmt --check
    cargo clippy --all-targets -- -D warnings
    cargo test
