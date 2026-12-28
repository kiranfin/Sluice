#!/bin/sh
set -eu

id "$SLUICE_TEST_USER" >/dev/null 2>&1 || adduser -D -s /bin/sh "$SLUICE_TEST_USER"
echo "$SLUICE_TEST_USER:$SLUICE_TEST_PASSWORD" | chpasswd

ssh-keygen -A
exec /usr/sbin/sshd -D -e
