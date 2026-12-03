# syntax=docker/dockerfile:1
# Runtime image for a prebuilt, statically linked executable at dist/app (Go, Rust, .NET self-contained, ...).
# Build context is the repository root: docker build -f deploy/Dockerfile -t ghcr.io/example/app:0.1.0 .
# For interpreted or framework-dependent apps, replace the base image by an exact-tag image of the runtime and keep the rest.
FROM gcr.io/distroless/static-debian12:nonroot@sha256:afa5c872c891853ca7fcf1f12c3edb23f7eeef36189728842dd51042ff57f7ab
WORKDIR /app
COPY --chown=65532:65532 dist/app /app/app
EXPOSE 8080
USER 65532:65532
# Distroless has no shell, curl or wget: the executable probes itself (exit 0 = healthy).
HEALTHCHECK --interval=30s --timeout=3s --start-period=10s --retries=3 CMD ["/app/app", "--healthcheck"]
ENTRYPOINT ["/app/app"]
