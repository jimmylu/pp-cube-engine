# Proposal

## Why
The Java client of the metric service (#136) has no runnable example, and the owner asked on 2026-11-25 that clients come with one that is close to a real use. Until now the pieces had only been joined by hand: assets, a release, the service in a container, a Java caller. The image holds the service since #137, so the example can run it.

## What Changes
- The example's shared storage holds a second business line, `claims`: its semantic assets, and their release `2026-12` as `ppcube-release` wrote it.
- The example's compose file runs the metric service: the same image started as its other binary, with the arguments of `deploy/metric-service.yaml`, and a connection file to the example's warehouse.
- `portal.json` has five questions by business metric with their answers: three answered, two refused.
- The Java back end asks them through `MetricClient`, checks each answer and each refusal, and prints the basis of an answer. The run's summary gains a line for them.
- A test holds the example true without running it: the committed release equals a release of the assets, the questions are planned or refused as stated, the service takes the shipped deployment's arguments.

## Non-goals
- The Python back end asking metrics: there is no Python client of the metric service.
- Row-level rules on metrics: the service does not know who asks.
- Releasing at run time. The release is in the store as a publisher would have left it; the example needs Docker and a JDK, not a Rust toolchain.
- More than one implementation of a metric in the example's assets.

## Capabilities
### New Capabilities
None.
### Modified Capabilities
- `client-java`: a runnable example of the metric client.

## Impact
`examples/insurance-analytics` (a business line in the store, a service, a connection file, questions, the Java back end, the runner, the README), a test and two dev-dependencies in `crates/pp-cube-conformance`, the client's README. The compile service of the example now also offers `claims/2026-12`, since both services read one storage. No crate changes behaviour.
