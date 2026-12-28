# Sluice

A fast, calm SFTP, FTPS and FTP client for Windows 11, built for a single user. It shows the
local and the remote folder side by side, uploads what changed, edits server files and has an
SSH terminal.

Plans and mockups agreed with the user live in `docs/`, which is not checked in. For what is
already built, the code and the design system (see below) are the reference.

## Stack and commands

- Stack: Rust (toolchain pinned in `rust-toolchain.toml`), GPUI with GPUI Kit, russh and
  russh-sftp, suppaftp, alacritty_terminal. No web view, no JavaScript.
- Run: `cargo run -p sluice-app`
- Format: `cargo fmt --all --check`
- Lint: `cargo clippy --workspace --all-targets --all-features -- -D warnings`
- Tests (unit and UI): `cargo nextest run --workspace`
- Tests against servers: `docker compose -f tests/servers/compose.yaml up -d --build`, then
  `cargo nextest run --workspace --run-ignored all`. See `tests/servers/README.md`.
- Dependencies: `cargo audit` and `cargo deny check`
- Screenshots: `cargo build -p sluice-app --features driver`, then pipe driver commands into the
  program with `GPUI_KIT_DRIVER=stdin` (for example `click id:new-server`,
  `resize 1100 760`, `screenshot artifacts/x.png`, `quit`). Point `SLUICE_DATA_DIR`, `APPDATA`
  and `USERPROFILE` at a scratch folder, so that no real data appears or changes. `cargo test`
  rebuilds the program without the driver, so build it again afterwards. The color scheme comes
  from `settings.json` there (`"appearance": {"scheme": "Hell"}`): the driver's `appearance`
  command only switches the toolkit, which leaves black text on dark fields.
- Scroll benchmark: `cargo run --release -p sluice-app --example scroll_bench`
- Typing benchmark of the editor: `cargo run --release -p sluice-app --example editor_bench`

## Layout

- `crates/sluice-core`: models and rules. No UI, no network.
- `crates/sluice-remote`: connections and transfers. No UI.
- `crates/sluice-app`: the GPUI app. Crates only depend downwards.
- App icon: `crates/sluice-app/assets/app-icon`, with `sluice-small.svg` for 16 to 24 px.
  `sluice.ico` is built from the two SVGs and checked in, so rebuild it when one of them changes.
  The logo inside the app is `assets/icons/logo-out.svg` and `logo-back.svg`.
- `tests/servers`: Docker test servers. Tests never touch real servers.
- Integration tests are one program per crate (`tests/ui`, `tests/docker`). Add a new test file
  as a module of its `main.rs`, never as a new file directly in `tests/`: every program there
  links everything again and fills the disk.

## Language

- Plans, markdown, code, comments, identifiers and commit messages are in English.
- Conversation with the user follows the user's language.
- Texts in the app are German and English, both in the same place: one `Text` each in
  `crates/sluice-app/src/strings.rs` and `strings/`.

## Commit messages

The user always commits. Never run `git commit`, `git push` or stage changes. At the end of
every answer, provide a pasteable commit message in a code block, always in this form:

    (short summary, one sentence)

    - detail1
    - detail2
    - detail3

English, hyphens as bullets, at most three of them.

## Versioning

Semantic versioning. `1.0.0` is the first stable release. The version lives in `Cargo.toml`
(`workspace.package.version`) and `CHANGELOG.md`. Each milestone in the product brief has its
agreed version. A new MINOR or MAJOR version only on the user's word, PATCH bumps within a
milestone are fine without asking.

## CI and releases

- `.github/workflows/tests.yml` runs on pull requests and when started by hand, not on every
  push, to save the free minutes: format, lint, tests, `cargo audit` and `cargo deny check` on
  Windows, the tests against servers on Linux.
- `.github/workflows/release.yml` runs on every push to `main`: the same checks, then a build
  job that may only read and builds the installer with `installer/sluice.iss`, then a publish
  job that holds the write token and runs no project code. The tag is `v<version>`, or
  `v<version>-build.<run>` if that version was released before. Release notes are the changelog
  section of the version, and `SHA256SUMS.txt` goes with the files.
- Actions are pinned to commit SHAs, with the version as a comment. Inno Setup has a fixed
  version in `release.yml`.

## Code rules

- Clean code: files under about 300 lines, functions under about 40, one job each.
- No dead code, no unused dependencies. Ask before adding a dependency that is not in the brief.
- No `unsafe`. No `unwrap` or `expect` outside tests unless a comment says why it cannot fail.
- Public items have a short doc comment that says why, not what.
- Unit tests for every rule, UI tests for critical flows, a regression test for every bug fix.
- No silent catches. Show a human message and log the technical detail with `tracing`.
- Secrets use `secrecy` types and never appear in logs or files.
- Names and data from a server are untrusted input. A component that draws such text cleans it
  first (`shown` and `shown_lines` in `components/file_name.rs`).

## Design system and UI

- Design system: https://claude.ai/artifact/MbsSPAJfKGaDgxsvCBkESJ (source of truth for tokens
  and components).
- Tokens in code: `crates/sluice-app/themes/*.json`. Components:
  `crates/sluice-app/src/components`.
- Views use only our components, never the GPUI Kit widgets directly. No colors in views that
  do not come from the theme.
- When tokens or components change, update the design system artifact too.
- UI checks replace the web-only design tools: driver screenshots of every view in all built-in
  themes at 1440x900 and 1100x760, compared with the mockup of the feature if there is one.
- Every data driven screen has loading, empty, error and success states.
- Look and feel: calm, precise, safe by default.

## Definition of done

Format, lint, tests, `cargo audit` and `cargo deny check` pass (report the results), no dead
code is left, docs are current, the changelog is updated and a commit message is provided.
