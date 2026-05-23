# rust-cli-template

A modern Rust CLI template for WSL-based development.

## Requirements

- Rust stable
- `cargo-nextest`
- `cargo-audit`
- `cargo-deny`

## Commands

```bash
cargo run -- greet --name Kota
cargo run -- greet --name Kota --format json
cargo c
cargo lint
cargo fmtc
cargo nt
cargo docs
cargo audit-deps
cargo deny check
typos
taplo fmt --check
```

Generate shell completions or a man page:

```bash
cargo run -- completions bash
cargo run -- man
```

## Layout

```text
AGENTS.md     coding-agent instructions with Karpathy-style guardrails
src/main.rs   CLI entry point
src/lib.rs    application logic
tests/        integration tests
docs/         project notes
```

## Start A New Project From This Template

```bash
~/src/rust-cli-template/scripts/new-from-template.sh my-new-cli
cd ~/src/my-new-cli
cargo run -- greet --name Kota
```
