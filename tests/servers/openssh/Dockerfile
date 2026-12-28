FROM debian:trixie-slim
RUN apt-get update \
    && apt-get install -y --no-install-recommends openssh-server htop vim locales sudo sudo-rs zip unzip \
    && rm -rf /var/lib/apt/lists/* \
    && sed -i 's/# en_US.UTF-8/en_US.UTF-8/' /etc/locale.gen && locale-gen
# The account that gets sudo-rs finds it under the usual name here.
RUN mkdir /opt/sudo-rs && ln -s "$(command -v sudo-rs)" /opt/sudo-rs/sudo
COPY sshd_config /etc/ssh/sshd_config
COPY entrypoint.sh /entrypoint.sh
ENTRYPOINT ["/bin/sh", "/entrypoint.sh"]
