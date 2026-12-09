# The pp-cube-engine service image.
#
#   scripts/vendor-sync.sh          # the build copies vendor/cube from the context
#   docker build -t pp-cube-engine-service .
#
# The image holds four binaries and no shell, and runs as a non-root user:
#
#   pp-cube-service             the compile service, and what the image starts
#                               by default; options in
#                               crates/pp-cube-service/README.md
#   ppcube-metric-service       the metric service; a container that is to be
#                               one names it as its command; options in
#                               crates/pp-semantic-service/README.md
#   ppcube-catalogue-service    the catalogue service, which reads the releases
#                               of a business line; options in
#                               crates/pp-semantic-catalogue-service/README.md
#   ppcube-gateway              the browser gateway, which signs a person in and
#                               fronts the metric service and the catalogue
#                               service over JSON; options in
#                               crates/pp-semantic-gateway/README.md
#
# They are four processes and never one: a container runs one of them. Only the
# metric service is given a connection to an engine; only the gateway talks to
# a browser.

# Base images are pinned by digest; the tag is kept for readers. Update both together.
FROM rust:1.98.1-slim-bookworm@sha256:ff521445a372125ed4f76e1453a1f8098f2d05332d1601d30db1c1f62757e730 AS build
WORKDIR /src
COPY rust-toolchain.toml Cargo.toml Cargo.lock ./
COPY crates crates
COPY templates templates
COPY vendor vendor
# --locked: the image is built from exactly the dependency set that was checked.
RUN cargo build --release --locked -p pp-cube-service -p pp-semantic-service -p pp-semantic-catalogue-service -p pp-semantic-gateway \
    && cp target/release/pp-cube-service /pp-cube-service \
    && cp target/release/ppcube-metric-service /ppcube-metric-service \
    && cp target/release/ppcube-catalogue-service /ppcube-catalogue-service \
    && cp target/release/ppcube-gateway /ppcube-gateway

FROM gcr.io/distroless/cc-debian12:nonroot@sha256:9dac0a79194e45a7da0158a9c6da57b217585af0786db3845d1f0ec1a0dd182f
COPY --from=build /pp-cube-service /usr/local/bin/pp-cube-service
COPY --from=build /ppcube-metric-service /usr/local/bin/ppcube-metric-service
COPY --from=build /ppcube-catalogue-service /usr/local/bin/ppcube-catalogue-service
COPY --from=build /ppcube-gateway /usr/local/bin/ppcube-gateway
COPY LICENSE NOTICE /usr/share/doc/pp-cube-engine/
USER nonroot
EXPOSE 50051 50061 50071 8443
ENTRYPOINT ["/usr/local/bin/pp-cube-service"]
