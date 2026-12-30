# Runtime image for an already-built s3browser binary — nothing is compiled here.
#
# The build context is a release tree, not the repository: bin/s3browser and
# share/. .github/workflows/build.yml assembles it from the release binary; to do
# it by hand:
#
#   cargo build --release --locked
#   rm -rf tmp/docker-context
#   install -D -m 755 target/release/s3browser tmp/docker-context/bin/s3browser
#   install -D -m 644 config.toml.example \
#     tmp/docker-context/share/doc/s3browser/config.toml.example
#   docker build -f packaging/Dockerfile --build-arg VERSION=0.1.15 tmp/docker-context
#
# The base must provide every glibc symbol the binary needs, so the binary cannot
# come from a builder much newer than trixie (glibc 2.41). Running it below fails
# the build when it does.
FROM debian:trixie-slim

LABEL org.opencontainers.image.source=https://github.com/andrewtheguy/s3browser

# CA roots for S3 over HTTPS.
RUN apt-get update && apt-get install -y --no-install-recommends \
      ca-certificates \
    && rm -rf /var/lib/apt/lists/*

# The version is part of the on-disk layout, not decoration: s3browser derives its
# paths from its own location — <prefix>/versions/<version>/bin/s3browser reads its
# configuration from <prefix>/etc and keeps state in <prefix>/var (see
# src/paths.rs).
ARG VERSION
RUN test -n "${VERSION}" || { echo "the VERSION build-arg is required" >&2; exit 1; }

COPY bin/s3browser /opt/s3browser/versions/${VERSION}/bin/s3browser
# The example config only: the web client is compiled into the binary.
COPY share /opt/s3browser/versions/${VERSION}/share

# `current` is the stable path the entrypoint uses; canonicalizing it is how the
# binary finds the versioned root. The server runs as a non-root user, which owns
# only the state directory.
ARG APP_UID=1000
ARG APP_GID=1000
RUN set -eu; \
    ln -s "versions/${VERSION}" /opt/s3browser/current; \
    groupadd --system --gid "${APP_GID}" app; \
    useradd --system --uid "${APP_UID}" --gid app --no-create-home \
      --home-dir /opt/s3browser/var --shell /usr/sbin/nologin app; \
    install -d -m 755 /opt/s3browser/etc; \
    install -d -m 700 -o app -g app /opt/s3browser/var; \
    got="$(/opt/s3browser/current/bin/s3browser --version)"; \
    test "$got" = "s3browser ${VERSION}" || { \
      echo "expected s3browser ${VERSION}, the binary reports: ${got}" >&2; exit 1; }

USER app

# Both come from outside (no VOLUME here: an anonymous volume just accumulates):
#
#   docker run -p 8170:8170 \
#     -v ./etc:/opt/s3browser/etc:ro -v ./var:/opt/s3browser/var ...
#
# etc holds login.password, encryption.key and the optional config.toml, or the
# S3BROWSER_* environment variables take their place. var holds the databases and
# must be writable by the user the container runs as. A config template ships at
# /opt/s3browser/current/share/doc/s3browser/config.toml.example.
EXPOSE 8170

# s3browser installs its own SIGINT/SIGTERM handler (src/server.rs) and spawns no
# child processes, so it is fine as PID 1 — no init shim needed.
ENTRYPOINT ["/opt/s3browser/current/bin/s3browser"]
CMD ["server"]
