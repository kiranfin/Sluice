#!/bin/sh
set -eu

id "$SLUICE_TEST_USER" >/dev/null 2>&1 || useradd --create-home --shell /bin/bash "$SLUICE_TEST_USER"
echo "$SLUICE_TEST_USER:$SLUICE_TEST_PASSWORD" | chpasswd

home="/home/$SLUICE_TEST_USER"
if [ -f /generated/id_ed25519.pub ]; then
    mkdir -p "$home/.ssh"
    cp /generated/id_ed25519.pub "$home/.ssh/authorized_keys"
    chown -R "$SLUICE_TEST_USER:" "$home/.ssh"
    chmod 700 "$home/.ssh"
    chmod 600 "$home/.ssh/authorized_keys"
fi

closed="${SLUICE_TEST_CLOSED_USER:-}"
if [ -n "$closed" ]; then
    id "$closed" >/dev/null 2>&1 || useradd --create-home --shell /bin/bash "$closed"
    echo "$closed:$SLUICE_TEST_PASSWORD" | chpasswd
fi

ssh-keygen -A
mkdir -p /run/sshd
exec /usr/sbin/sshd -D -e
