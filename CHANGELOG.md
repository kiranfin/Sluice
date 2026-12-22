# Changelog

## 0.2.0 (in development)

Connect and browse (milestone 1).

- Server list with add, change and remove.
- Login with password, key file (OpenSSH and PuTTY) or a question every time. Passwords are kept
  in the Windows Credential Manager.
- A new server key has to be confirmed. A changed one blocks the connection before anything is
  sent.
- Import from FileZilla. Its file is only read.
- Local and server folder side by side, with sorting and hidden files.
- FTP and FTPS servers are listed, but connecting to them comes later.
- The component showcase is now the "Bausteine" page. The sample file view is gone.

## 0.1.0

Project setup (milestone 0).

- Product brief, agent rules and design system.
- Cargo workspace with three crates, strict lints, unit, UI and server tests.
- App window with own title bar, three themes, accents, row heights and fonts.
- Component showcase with a file view that looks like the mockup, filled with sample data.
- Risk tests for the UI toolkit, SFTP, terminal rendering and FTPS session reuse.
