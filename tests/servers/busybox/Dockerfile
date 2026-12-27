# The same programs as on small servers and many containers: `tail` and the shell of BusyBox.
FROM alpine:3.22
RUN apk add --no-cache openssh-server
COPY sshd_config /etc/ssh/sshd_config
COPY entrypoint.sh /entrypoint.sh
ENTRYPOINT ["/bin/sh", "/entrypoint.sh"]
