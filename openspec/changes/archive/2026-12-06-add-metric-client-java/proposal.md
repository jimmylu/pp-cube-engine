# Proposal

## Why
The metric service (#134) has a contract and no client. The callers are mainly Java back ends; each would generate stubs and write the same reading of a `oneof` by hand, and the first to forget a case would take a refusal for an empty answer. This is the last change of the compute loop whose order the owner confirmed on 2026-12-05.

## What Changes
- `MetricClient` in the Java client artifact, beside `CubeEngineClient`: `compute`, `check`, `metrics`, `metric`, with the same builder (TLS, a private authority, a token, a deadline, plaintext for loopback only).
- Its results as Java values: `MetricAnswer` (columns by id and kind, rows of `String`, `Double`, `Boolean` or `null`, the basis as JSON), `MetricRefusedException` with a code, a place and the considered implementations, `MetricFailedException` with the step.
- The artifact's stubs are generated from both contracts of the checkout.
- `docs/design/semantic-layer.md` 0.18 and its translation; three READMEs.

## Non-goals
- A runnable example. The example of the repository is on the compile service; one on the metric service needs released assets for its scenario and an image of the metric service, and is its own change.
- A Python client.
- Parsing the basis, the plan or a metric's definition into Java types: they are JSON in the contract.
- Retries. The client reports; the caller decides.

## Capabilities
### New Capabilities
None.
### Modified Capabilities
- `client-java`: the client of the metric service.

## Impact
`clients/java` (the build generates from a second contract; seven new source files; the existing client is not changed), a test in `crates/pp-cube-conformance` that holds the client to the contract, one design and its translation, three READMEs. No Rust crate changes behaviour. The artifact's name and version stay.
