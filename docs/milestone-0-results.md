# Milestone 0: risk test results

Measured on 2026-12-22 on the target PC (Windows 11, Radeon RX 9060 XT, 165 Hz screen) against
the Docker test servers on the same machine.

## UI toolkit (GPUI 0.3.0 with GPUI Kit 1.1.0): passed

- Own title bar, three color schemes, three accents, three row heights and three fonts switch at
  runtime.
- List with 10,000 rows, a new screen of rows on every frame, release build: 589 frames, median
  6.0 ms, slowest 7.6 ms, no late frame (three runs).
- The file list uses GPUI's `uniform_list` with our own row instead of the Kit's `DataTable`,
  because the rows of the mockup are not a table.

## SFTP (russh 0.66): passed

1 GiB, release build, content compared by hash.

| Client | Upload | Download |
|---|---|---|
| Sluice | 233 MiB/s | 175 MiB/s |
| OpenSSH `sftp` | 220 MiB/s | 188 MiB/s |

The SSH window had to be raised from 2 MiB to 16 MiB for this. FileZilla was not measured by
the test; to compare, transfer the same file with FileZilla from the test server.

## Terminal (alacritty_terminal 0.26): passed

`htop` runs over SSH and is drawn with colors and aligned columns. Keyboard input, scrollback,
resize and copy are not built yet (milestone 4).

## FTPS (suppaftp 13.1 with rustls): passed with TLS 1.2 only

| Server | TLS 1.2 | TLS 1.3 |
|---|---|---|
| vsftpd 3.0.5, `require_ssl_reuse=YES` | works | works |
| ProFTPD with TLS session reuse | works | fails |

With TLS 1.3 rustls uses every session ticket once and uploads bring no new one, so ProFTPD
rejects the fourth data connection. **Decision for milestone 5: FTPS is limited to TLS 1.2.**
A control run without session reuse fails on both servers, so the test really checks it.

vsftpd does not know `MLSD`, so FTP listings need the `LIST` fallback.

## Found on the way

- GPUI 0.3.0 needs Rust 1.100, pinned in `rust-toolchain.toml`.
- The crypto library behind russh needs NASM on Windows unless its prebuilt objects are
  switched on. `Cargo.toml` does that.
- vsftpd in Docker crashes when it is process 1; the compose file adds an init process.
- OpenSSH blocks a source after failed logins; the test server switches that off.
