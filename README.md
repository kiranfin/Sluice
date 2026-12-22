# Sluice

A fast, calm SFTP, FTPS and FTP client for Windows 11.

Version 0.2.0 connects to SFTP servers and shows the local and the server folder side by side.
It can import your servers from FileZilla. It cannot transfer, edit or delete files yet, and it
cannot connect to FTP or FTPS servers yet.

## Run

    cargo run -p sluice-app

The toolchain in `rust-toolchain.toml` is installed automatically by rustup.

## Your data

Sluice keeps its server list, the trusted server keys, the settings and a log in
`%APPDATA%\Sluice`. Passwords are in the Windows Credential Manager under "Sluice". Set
`SLUICE_DATA_DIR` to use another folder.

## Test

    cargo test --workspace

Tests against servers need Docker, see `tests/servers/README.md`.

## Documents

- `docs/product-brief.md`: what Sluice is meant to do.
- `docs/milestone-0-results.md`: what the risk tests showed.
- `AGENTS.md`: rules and commands for working on the code.
