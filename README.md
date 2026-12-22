# Sluice

A fast, calm SFTP, FTPS and FTP client for Windows 11.

Version 0.1.0 is the foundation: the design, a component showcase and the first risk tests.
It cannot connect to your servers yet.

## Run

    cargo run -p sluice-app

The toolchain in `rust-toolchain.toml` is installed automatically by rustup.

## Test

    cargo test --workspace

Tests against servers need Docker, see `tests/servers/README.md`.

## Documents

- `docs/product-brief.md`: what Sluice is meant to do.
- `docs/milestone-0-results.md`: what the risk tests showed.
- `AGENTS.md`: rules and commands for working on the code.
