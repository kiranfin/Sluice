#!/bin/sh
set -eu

id "$SLUICE_TEST_USER" >/dev/null 2>&1 || useradd --create-home --shell /bin/bash "$SLUICE_TEST_USER"
echo "$SLUICE_TEST_USER:$SLUICE_TEST_PASSWORD" | chpasswd

# Both FTP servers share one certificate, whichever starts first creates it.
if [ ! -s /generated/server.pem ]; then
    openssl req -x509 -newkey rsa:2048 -nodes -days 3650 \
        -subj "/CN=localhost" \
        -addext "subjectAltName=DNS:localhost,IP:127.0.0.1" \
        -addext "basicConstraints=critical,CA:FALSE" \
        -keyout /generated/server.key -out /generated/server.pem
fi

mkdir -p /var/run/vsftpd/empty
touch /var/log/vsftpd.log
tail -F /var/log/vsftpd.log &
exec /usr/sbin/vsftpd /etc/vsftpd.conf
