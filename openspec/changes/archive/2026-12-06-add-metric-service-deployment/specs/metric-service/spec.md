## ADDED Requirements

### Requirement: A metrics endpoint
With a metrics address the service SHALL answer `GET /metrics` in the Prometheus text format and no other path: calls by the call and how they ended, a call that was not admitted among them; the queries being computed and their limit; the releases kept open; and the version. No release, metric, query or credential SHALL be a label or a value.
#### Scenario: P2-SVC-008 What the metrics say
- **WHEN** the service is scraped before any call, then after a call without a token, two checks, a check that is refused and a computation whose engine cannot be reached, and other paths are asked
- **THEN** the first scrape has the limit, no computation, no release open and the version, and no call; the second counts each call by its outcome, with one release open; nothing a caller wrote is in it; and the other paths are not found

### Requirement: The shipped deployment
The repository SHALL hold a manifest that deploys the metric service as three replicas, replaced one at a time and never fewer than two, from the compile service's image and version with the metric service as its command, with a secret of its own that the compile service's manifest does not name. Its arguments SHALL start the service; its probe SHALL ask the metrics port; its connection file SHALL hold no secret; and the engine's timeout, the drain and the grace period SHALL be in that order.
#### Scenario: P2-SVC-009 Started from the manifest
- **WHEN** the manifest is read, and the service is started with exactly its arguments, only paths and ports changed, with its connection file, a certificate and a token, then probed, asked over TLS without and with the token, and sent the signal an orchestrator sends while a client holds its connection
- **THEN** the manifest states its replicas, its image as the compile service's, its command as a binary the image holds, and its own secret; the timeout, the drain and the grace period are in order; the service starts, answers the probe, asks for the token over TLS and serves with it; and on the signal it exits cleanly and promptly
