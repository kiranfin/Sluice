# Test servers

Seven throwaway servers, reachable from this computer only.

| Service | Address | Purpose |
|---|---|---|
| openssh | 127.0.0.1:2222 | SFTP and terminal |
| codes | 127.0.0.1:2223 | SFTP with one-time codes |
| busybox | 127.0.0.1:2224 | SSH with the shell and small programs of BusyBox, without `zip` |
| inner | `inner:22`, only through openssh | A server behind a jump host |
| vsftpd | 127.0.0.1:2121 | FTPS that requires TLS session reuse, and plain FTP |
| proftpd | 127.0.0.1:2122 | FTPS with MLSD |
| pureftpd | 127.0.0.1:2123 | Plain FTP that shows linked folders as folders (`-b`) |

User `sluice`, password `sluice-test-password-7f3a`. These are test values and protect nothing.

Before the first start, create the login key the SSH server trusts (PowerShell):

    mkdir tests/servers/generated
    ssh-keygen -t ed25519 -N '""' -f tests/servers/generated/id_ed25519

Start:

    docker compose -f tests/servers/compose.yaml up -d --build

The FTPS certificate is written to `tests/servers/generated` on the first start.

## Jump host

`inner` has no port on this computer. In Sluice, save `openssh` (127.0.0.1:2222) and a second
server with address `inner`, port 22, and choose the first under "Verbinden über". The account
`sluice-closed` on `openssh`, with the same password, may not forward connections.

## An account without commands

`sluice-files` on `openssh`, with the same password, may only transfer files. A command there
answers nothing, which Sluice has to tell from a command that did nothing.

## sudo

On `openssh`, three further accounts with the same password may use `sudo`: `sluice-sudo` is
asked for it, `sluice-rs` too but gets `sudo-rs`, and `sluice-free` is not asked. `sluice` may
not use it. To try it by hand, log in as `sluice-sudo`, go to `/etc` and open
`sluice-test.conf`, which only root may read. "Log ansehen" on the same file offers to follow it
with `sudo`.

## Server commands and upload on save

Commands run in the login shell of the account, so any line works on `openssh`, such as
`for i in 1 2 3; do echo $i; sleep 1; done` to watch output arrive and to stop it.

For upload on save, save `openssh` with a folder of this computer and `/home/sluice` as its pair
and tick "Beim Speichern hochladen". To see a file stay because it is newer on the server, change
it there and then save it here:

    docker compose -f tests/servers/compose.yaml exec -u sluice openssh sh -c 'echo other > /home/sluice/index.html'

## Live log

On `openssh` or `busybox`, let a file grow and choose "Log ansehen" for it:

    docker compose -f tests/servers/compose.yaml exec -u sluice openssh sh -c \
        'while true; do echo "$(date) [warn] still here"; sleep 1; done >> /home/sluice/test.log'

## Search and archives

"Auf dem Server suchen" (Ctrl+Shift+F) and "Entpacken …" and "Packen …" work on `openssh` and
`busybox`. The second one has no `zip`, and its `grep` and `tar` say other things than the GNU
ones. Some files to try them with:

    docker compose -f tests/servers/compose.yaml exec -u sluice openssh sh -c \
        'mkdir -p ~/try/shop/css && echo "body {}" > ~/try/shop/css/shop.css && cd ~/try && tar -czf shop.tar.gz shop && zip -qr shop.zip shop'

## One-time codes

The `codes` server has two accounts, both with the password above where one is asked:

- `sluice`: password, then code
- `sluice-key`: the login key, then code; only three sessions per connection

To try them by hand, add the secret `SLUICETESTSECRET234567AAAA` to an authenticator app
(manual entry, time based). The server gives up on a login after 30 seconds. The secret is a
test value and protects nothing.
