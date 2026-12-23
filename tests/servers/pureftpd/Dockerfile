FROM debian:trixie-slim
RUN apt-get update \
    && apt-get install -y --no-install-recommends pure-ftpd \
    && rm -rf /var/lib/apt/lists/*
COPY entrypoint.sh /entrypoint.sh
ENTRYPOINT ["/bin/sh", "/entrypoint.sh"]
