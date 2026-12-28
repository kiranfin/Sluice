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

# Further accounts with the same password, restricted in sshd_config.
for user in "${SLUICE_TEST_CLOSED_USER:-}" "${SLUICE_TEST_FILES_USER:-}"; do
    [ -n "$user" ] || continue
    id "$user" >/dev/null 2>&1 || useradd --create-home --shell /bin/bash "$user"
    echo "$user:$SLUICE_TEST_PASSWORD" | chpasswd
done

# Accounts that may use sudo, with the same password. The one in SLUICE_TEST_FREE_USER is not
# asked for it. The first account above may not use sudo at all.
for user in "${SLUICE_TEST_SUDO_USER:-}" "${SLUICE_TEST_RS_USER:-}" "${SLUICE_TEST_FREE_USER:-}"; do
    [ -n "$user" ] || continue
    id "$user" >/dev/null 2>&1 || useradd --create-home --shell /bin/bash "$user"
    echo "$user:$SLUICE_TEST_PASSWORD" | chpasswd
    rule="ALL"
    [ "$user" != "${SLUICE_TEST_FREE_USER:-}" ] || rule="NOPASSWD: ALL"
    echo "$user ALL=(ALL:ALL) $rule" > "/etc/sudoers.d/$user"
    chmod 440 "/etc/sudoers.d/$user"
done

# A file of root, to open and save by hand.
[ -f /etc/sluice-test.conf ] || echo "# Only root may read this." > /etc/sluice-test.conf
chmod 600 /etc/sluice-test.conf

ssh-keygen -A
mkdir -p /run/sshd
exec /usr/sbin/sshd -D -e
