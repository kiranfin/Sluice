<img src="crates/sluice-app/assets/app-icon/sluice.svg" width="96" alt="Sluice icon">

# Sluice

A fast, calm SFTP, FTPS and FTP client for Windows 11.

Version 0.7.1 connects to SFTP, FTPS and FTP servers, several at once in tabs, shows the local and the server
folder side by side, marks what differs and transfers files and folders in both directions. Look,
layout, sizes and shortcuts can be set and are kept, and Strg+K searches files, servers and
commands. It can import your servers from FileZilla. Server
files can be edited in your editor, and every save is uploaded. SFTP tabs have an SSH terminal
below or beside the files, or in a window of its own.

## Install

Every release on GitHub has `Sluice-<version>-setup.exe`, which installs for the current user
without administrator rights, and `Sluice-<version>-portable.exe`, which runs as it is. Neither is
signed, so Windows SmartScreen asks before the first start ("Weitere Informationen", "Trotzdem
ausführen").

## Run

    cargo run -p sluice-app

The toolchain in `rust-toolchain.toml` is installed automatically by rustup.

## Your data

Sluice keeps its server list, the trusted server keys and certificates, the settings, the open tabs, a record of
past transfers, your color schemes, copies of the files being edited and a log in `%APPDATA%\Sluice`. Passwords are in the Windows Credential Manager under "Sluice". Set
`SLUICE_DATA_DIR` to use another folder.

## Color schemes of your own

A file `themes/<name>.json` in the data folder is a scheme called `<name>`. It names the built-in
scheme it starts from (`graphit`, `aubergine`, `hell`, `mitternacht`, `wald`, `espresso`,
`schwarz`, `sand` or `nebel`) and the colors that differ:

    { "base": "graphit", "bg": "#0B120D", "panel": "#111A14" }

"Neu aus diesem" under Einstellungen, Aussehen writes such a file with every color in it. The
names are those of `crates/sluice-app/themes/graphit.json`.

## Test

    cargo test --workspace

Tests against servers need Docker, see `tests/servers/README.md`.

## Documents

- `docs/product-brief.md`: what Sluice is meant to do.
- `docs/milestone-0-results.md`: what the risk tests showed.
- `AGENTS.md`: rules and commands for working on the code.
