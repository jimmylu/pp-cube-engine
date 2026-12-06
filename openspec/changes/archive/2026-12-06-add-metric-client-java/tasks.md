# Tasks

## 1. The client

- [x] 1.1 The build generates stubs from both contracts; `mvn verify`.
- [x] 1.2 `MetricClient` and its values and exceptions; five tests against a stand-in service in `MetricClientTest`.
- [x] 1.3 Held to the contract; verified by P2-CLIENT-001.
- [x] 1.4 Against the real service on a real Presto, by hand.

## 2. Documents

- [x] 2.1 `docs/design/semantic-layer.md` 0.18 with its translation; the client's README, the service's README and the top README.

## Workflow follow-up

- Archived in the same pull request.
- Next, to be confirmed with the owner: a runnable example on the metric service, which needs an image of the service; the Python client.
- Collected for a rework change: the builder and the bearer token shared by the two Java clients.
