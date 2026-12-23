#!/bin/sh
set -eu

id "$SLUICE_TEST_USER" >/dev/null 2>&1 || useradd --create-home --shell /bin/bash "$SLUICE_TEST_USER"
echo "$SLUICE_TEST_USER:$SLUICE_TEST_PASSWORD" | chpasswd

# -b is the point of this server: it then shows links to folders as ordinary folders.
exec /usr/sbin/pure-ftpd -b -A -E -l unix -S 21 -P 127.0.0.1 -p 21300:21310
