FROM mcr.microsoft.com/devcontainers/rust:2-1-trixie@sha256:b7d424781c0e8b5b2897f0c57cb69a15675cc2bbd260be24dce6e0672914830e

# trixie only has mold 2.37.1
ADD --checksum=sha256:9254744b9abdc64614d3a1fdd9b651344f5e41d2519e1a17dc41ff65a37bd76d https://github.com/rui314/mold/releases/download/v3.1.0/mold-3.1.0-x86_64-linux.tar.gz /tmp/mold-x86_64.tar.gz
ADD --checksum=sha256:0d909d590c4e4bdba49722cf7a6c5afabc1475823d27e5af677eb58bb8f4118e https://github.com/rui314/mold/releases/download/v3.1.0/mold-3.1.0-aarch64-linux.tar.gz /tmp/mold-aarch64.tar.gz

RUN tar --extract --gzip --no-same-owner --strip-components 1 \
        --directory /usr/local \
        --file "/tmp/mold-$(uname --machine).tar.gz" \
    && rm /tmp/mold-*.tar.gz
