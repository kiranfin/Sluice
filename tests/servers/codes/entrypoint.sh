#!/bin/sh
set -eu

for user in "$SLUICE_TEST_USER" "$SLUICE_TEST_KEY_USER"; do
    id "$user" >/dev/null 2>&1 || useradd --create-home --shell /bin/bash "$user"
    echo "$user:$SLUICE_TEST_PASSWORD" | chpasswd

    secret="/home/$user/.google_authenticator"
    rm -f "$secret"
    printf '%s\n" TOTP_AUTH\n' "$SLUICE_TEST_TOTP_SECRET" >"$secret"
    chown "$user:" "$secret"
    chmod 400 "$secret"
done

home="/home/$SLUICE_TEST_KEY_USER"
if [ -f /generated/id_ed25519.pub ]; then
    mkdir -p "$home/.ssh"
    cp /generated/id_ed25519.pub "$home/.ssh/authorized_keys"
    chown -R "$SLUICE_TEST_KEY_USER:" "$home/.ssh"
    chmod 700 "$home/.ssh"
    chmod 600 "$home/.ssh/authorized_keys"
fi

ssh-keygen -A
mkdir -p /run/sshd
exec /usr/sbin/sshd -D -e
