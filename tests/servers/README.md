# Test servers

Five throwaway servers, reachable from this computer only.

| Service | Address | Purpose |
|---|---|---|
| openssh | 127.0.0.1:2222 | SFTP and terminal |
| codes | 127.0.0.1:2223 | SFTP with one-time codes |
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

## One-time codes

The `codes` server has two accounts, both with the password above where one is asked:

- `sluice`: password, then code
- `sluice-key`: the login key, then code; only three sessions per connection

To try them by hand, add the secret `SLUICETESTSECRET234567AAAA` to an authenticator app
(manual entry, time based). The server gives up on a login after 30 seconds. The secret is a
test value and protects nothing.
