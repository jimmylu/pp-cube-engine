# Notes

## Done

- `pp-semantic-service` and `ppcube-metric-service`: `Compute`, `Check`, `ListMetrics`, `GetMetric` and health over gRPC, with their host.
- A release is opened by names only.

## Verified

- `cargo test -p pp-semantic-service`: P2-SVC-001 to 005 by calling the service with a stand-in engine; P2-SVC-006 by starting the process and asking it over the network.
- P2-SVC-007 by hand on 2026-12-06 on Presto 0.296 and Druid 26.0.0, from the images the engine tiers pin and with the tiers' own fixture loaders: the process, asked over the network, returned 3400, 5450 and 300 for paid by line, at its first run on both.
- P2-COMP-001: eleven names that are a path, empty, hidden or not a name are refused before a key is built. With the check removed the test fails on the first of them.

## Not verified

- P2-SVC-007 in CI: the harness does not list this crate yet.
- TLS as served by this process. The option and the rule that it is needed beyond loopback are tested; a client over TLS is not. The code is the compile service's, which has such a test.
- Drain on a signal, for the same reason.
- Load: how many computations a replica holds.

## Learned

- The path through `..` was in merged code (#132). It did not matter from the command line and would have from a request; reading the library again as a service's dependency is what showed it.
- A panic in a computation ends as `INTERNAL` and gives its permit back; seen by a test's own mistake.

## Open

- An image and a deployment for the service.
- Where a caller's identity and permissions come from.
- Whether the service should watch the repository once a version in effect exists.
