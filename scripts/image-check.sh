#!/usr/bin/env bash
# Builds the service image and proves containers made from it work.
#
# As the compile service, which the image starts by default: it serves an
# encrypted, authenticated compilation, refuses an unidentified caller, exposes
# metrics, runs as a non-root user and stops cleanly.
#
# As the metric service, one of the image's other binaries, named as the command: it
# starts, answers its probe, asks a caller over TLS for the token and reads a
# call from one that has it, counts both, runs as a non-root user and stops
# cleanly. It is given no engine: what it computes is proved in the engine tiers.
#
# Needs Docker, openssl, curl and the Rust toolchain (for the example client).
# Run scripts/vendor-sync.sh first: the image is built from the pinned upstream
# sources in the build context. Nothing is published; the image tag exists only
# on this machine and is removed afterwards.

set -euo pipefail
cd "$(dirname "$0")/.."

IMAGE="pp-cube-engine-service:check-$$"
NAME="pp-cube-engine-image-check-$$"
METRIC_NAME="pp-cube-engine-image-check-metric-$$"
WORK=$(mktemp -d)
UPSTREAM_MANIFEST="vendor/cube/rust/cube/Cargo.toml"
fail() { echo "check image: FAILED — $1" >&2; exit 1; }
cleanup() {
  docker rm --force "$NAME" >/dev/null 2>&1 || true
  docker rm --force "$METRIC_NAME" >/dev/null 2>&1 || true
  docker image rm --force "$IMAGE" >/dev/null 2>&1 || true
  rm -rf "$WORK"
}
trap cleanup EXIT

[[ -f "$UPSTREAM_MANIFEST" ]] || fail "the pinned upstream is not checked out; run scripts/vendor-sync.sh"

echo "image: building" >&2
docker build --quiet --tag "$IMAGE" . >/dev/null || fail "build"
cargo build --quiet --locked -p pp-cube-service --example compile || fail "example client"
CLIENT=target/debug/examples/compile

# The container runs as a non-root user, so what it reads must be world-readable.
chmod 755 "$WORK"
cat > "$WORK/openssl.cnf" <<'CONFIG'
[req]
distinguished_name=dn
x509_extensions=ext
prompt=no
[dn]
CN=localhost
[ext]
subjectAltName=DNS:localhost,IP:127.0.0.1
basicConstraints=critical,CA:FALSE
CONFIG
openssl req -x509 -newkey rsa:2048 -nodes -days 2 -config "$WORK/openssl.cnf" \
  -keyout "$WORK/key.pem" -out "$WORK/cert.pem" >/dev/null 2>&1 || fail "certificate"
openssl rand -hex 16 > "$WORK/read.token"
cat > "$WORK/model.yaml" <<'MODEL'
cubes:
- name: sales
  data_source: warehouse
  sql_table: dw.sales
  measures:
  - {name: amount, type: sum, sql: "{CUBE}.amount"}
MODEL
chmod 644 "$WORK"/*

echo "image: starting a container" >&2
docker run --detach --name "$NAME" \
  --publish 127.0.0.1::50051 --publish 127.0.0.1::9100 \
  --volume "$WORK:/config:ro" "$IMAGE" \
  --model v1=/config/model.yaml --data-source warehouse=presto \
  --listen 0.0.0.0:50051 --metrics-listen 0.0.0.0:9100 \
  --tls-cert /config/cert.pem --tls-key /config/key.pem \
  --token-file /config/read.token >/dev/null || fail "start"
for _ in $(seq 1 60); do
  docker logs "$NAME" 2>/dev/null | grep -q '^listening ' && break
  [[ "$(docker inspect --format '{{.State.Running}}' "$NAME")" == true ]] || fail "the container exited"
  sleep 0.5
done
docker logs "$NAME" 2>/dev/null | grep -q '^listening ' || fail "no readiness line"
port=$(docker port "$NAME" 50051/tcp | head -1 | sed 's/.*://')
metrics_port=$(docker port "$NAME" 9100/tcp | head -1 | sed 's/.*://')
query='{"measures":["sales.amount"],"limit":5,"offset":5}'

echo "image: compiling through the container" >&2
compiled=$("$CLIENT" "https://127.0.0.1:$port" v1 presto "$query" "$WORK/cert.pem" "$WORK/read.token") \
  || fail "an identified caller was not served"
grep -q '^SELECT ' <<<"$compiled" || fail "no SQL returned"
grep -q -- '-- session: offset_clause_enabled=true' <<<"$compiled" || fail "no session property returned"
if refused=$("$CLIENT" "https://127.0.0.1:$port" v1 presto "$query" "$WORK/cert.pem" 2>&1); then
  fail "a caller without a token was served"
fi
grep -q 'Unauthenticated' <<<"$refused" || fail "a caller without a token was not refused as unauthenticated"
metrics=$(curl --silent --fail --max-time 5 "http://127.0.0.1:$metrics_port/metrics") || fail "metrics"
grep -q 'ppcube_requests_total{rpc="Compile",outcome="ok"} 1' <<<"$metrics" || fail "the compilation was not counted"

[[ "$(docker inspect --format '{{.Config.User}}' "$NAME")" == nonroot ]] || fail "the container does not run as nonroot"
docker stop --time 20 "$NAME" >/dev/null || fail "stop"
[[ "$(docker inspect --format '{{.State.ExitCode}}' "$NAME")" == 0 ]] || fail "the container did not stop cleanly"

# The image's other binary: the metric service. A repository without a release
# and a connection file whose engine is not there are enough to start it; a
# call is read up to where it would need a release.
mkdir "$WORK/repository"
cat > "$WORK/connections.yaml" <<'CONNECTIONS'
data_sources:
  warehouse:
    engine: presto
    url: http://127.0.0.1:1
    user: image-check
CONNECTIONS
chmod 755 "$WORK/repository"
chmod 644 "$WORK/connections.yaml"

echo "image: starting a container as the metric service" >&2
docker run --detach --name "$METRIC_NAME" \
  --publish 127.0.0.1::50061 --publish 127.0.0.1::9101 \
  --volume "$WORK:/config:ro" \
  --entrypoint /usr/local/bin/ppcube-metric-service "$IMAGE" \
  --listen 0.0.0.0:50061 --metrics-listen 0.0.0.0:9101 \
  --tls-cert /config/cert.pem --tls-key /config/key.pem \
  --token-file /config/read.token \
  --repository /config/repository --connections /config/connections.yaml >/dev/null || fail "metric service: start"
for _ in $(seq 1 60); do
  docker logs "$METRIC_NAME" 2>/dev/null | grep -q '^metrics ' && break
  [[ "$(docker inspect --format '{{.State.Running}}' "$METRIC_NAME")" == true ]] || fail "metric service: the container exited"
  sleep 0.5
done
docker logs "$METRIC_NAME" 2>/dev/null | grep -q '^listening ' || fail "metric service: no readiness line"
metric_port=$(docker port "$METRIC_NAME" 50061/tcp | head -1 | sed 's/.*://')
metric_metrics_port=$(docker port "$METRIC_NAME" 9101/tcp | head -1 | sed 's/.*://')

# One gRPC call by hand: an empty message, framed. The status of the call is
# in the response's headers, since the service answers without a body.
printf '\0\0\0\0\0' > "$WORK/empty.grpc"
called() {
  curl --silent --http2 --max-time 10 --cacert "$WORK/cert.pem" --output /dev/null --dump-header - \
    --header 'content-type: application/grpc' --header 'te: trailers' "$@" \
    --data-binary "@$WORK/empty.grpc" \
    "https://localhost:$metric_port/ppcube.metric.v1.MetricService/ListMetrics" \
    --resolve "localhost:$metric_port:127.0.0.1" | tr -d '\r' | sed -n 's/^grpc-status: //p'
}
echo "image: asking the metric service" >&2
# 16 is UNAUTHENTICATED: encrypted, and a caller without the token is refused.
[[ "$(called)" == 16 ]] || fail "metric service: a caller without a token was not refused as unauthenticated"
# 3 is INVALID_ARGUMENT: the token admitted the caller, and the service read a
# request that names no release.
[[ "$(called --header "authorization: Bearer $(cat "$WORK/read.token")")" == 3 ]] \
  || fail "metric service: an identified caller's request was not read"
metric_metrics=$(curl --silent --fail --max-time 5 "http://127.0.0.1:$metric_metrics_port/metrics") || fail "metric service: metrics"
grep -q 'ppcube_metric_requests_total{rpc="ListMetrics",outcome="unauthenticated"} 1' <<<"$metric_metrics" \
  || fail "metric service: the refused call was not counted"
grep -q '^ppcube_metric_computing_limit ' <<<"$metric_metrics" || fail "metric service: no limit in the metrics"

[[ "$(docker inspect --format '{{.Config.User}}' "$METRIC_NAME")" == nonroot ]] || fail "metric service: the container does not run as nonroot"
docker stop --time 20 "$METRIC_NAME" >/dev/null || fail "metric service: stop"
[[ "$(docker inspect --format '{{.State.ExitCode}}' "$METRIC_NAME")" == 0 ]] || fail "metric service: the container did not stop cleanly"

echo "check image: PASSED — built; compile service: served an encrypted authenticated compilation, refused an unidentified caller, exposed metrics, ran as nonroot, stopped cleanly; metric service: started from the same image, asked for its token over TLS, read an identified call, exposed metrics, ran as nonroot, stopped cleanly"
