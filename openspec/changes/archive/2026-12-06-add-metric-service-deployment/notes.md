# Notes

## Done

- A metrics endpoint on the metric service; the image holds both binaries; a manifest and its documentation.

## Verified

- `cargo test -p pp-semantic-service`: P2-SVC-008 and P2-SVC-009 with the earlier seven. P2-SVC-009 starts the binary with the manifest's own arguments, connects over TLS with the token, asks the probe's path and stops it with SIGTERM while a client holds its connection: it exits cleanly in under a second.
- By hand on 2026-12-06: the image built from this `Dockerfile` (about 79 MB, user `nonroot`, entry point the compile service). A container of it, started with `ppcube-metric-service` as its command, TLS and a token, a read-only repository and connection file: it printed its two addresses; a Java program through `MetricClient` with `trust` and `token` listed the metrics, got a plan, and got a failure `EXECUTE` for an engine that is not there; without the token it was `UNAUTHENTICATED`; `/metrics` counted those four calls by outcome; `docker stop` ended it with exit code 0. The image without a command printed the compile service's usage.
- A Java client holding an idle connection does not hold the service back on SIGTERM: it exited in 0.1 s, by hand.
- With this, two things the service change (#134) and the client change (#136) had left unverified are verified: TLS as served by this process with the drain on a signal, and TLS with a token from Java.

## Not verified

- The manifest applied to a cluster. Its arguments, its connection file and its numbers are tested; Kubernetes itself is not run here.
- The image check of CI exercising the metric binary: that script is the harness's and still starts the compile service only.
- arm64 for this binary locally; CI's `aarch64` job builds and tests the workspace.

## Learned

- A test on a single-threaded runtime that blocks in `wait()` keeps its own client from answering the service's goodbye, and the service then waits out its drain. It looked like a service that does not stop; by hand, with a real client, it stops at once. The wait is now off the test's thread.
- A peer that neither closes nor answers does keep the service until the drain ends, after which it exits with an error. The same holds for the compile service.

## Open

- Whether a drain that ends with connections open should be an error or a clean exit.
- Durations as a histogram.
