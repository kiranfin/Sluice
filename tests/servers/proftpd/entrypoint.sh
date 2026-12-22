#!/bin/sh
set -eu

id "$SLUICE_TEST_USER" >/dev/null 2>&1 || useradd --create-home --shell /bin/bash "$SLUICE_TEST_USER"
echo "$SLUICE_TEST_USER:$SLUICE_TEST_PASSWORD" | chpasswd

if [ ! -s /generated/server.pem ]; then
    openssl req -x509 -newkey rsa:2048 -nodes -days 3650 \
        -subj "/CN=localhost" \
        -addext "subjectAltName=DNS:localhost,IP:127.0.0.1" \
        -addext "basicConstraints=critical,CA:FALSE" \
        -keyout /generated/server.key -out /generated/server.pem
fi

mkdir -p /run/proftpd
touch /var/log/proftpd-tls.log
tail -F /var/log/proftpd-tls.log &
exec /usr/sbin/proftpd --nodaemon
