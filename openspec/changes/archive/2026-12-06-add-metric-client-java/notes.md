# Notes

## Done

- `MetricClient` for Java, in the client artifact, generated from the metric service's contract.

## Verified

- `mvn -f clients/java/pom.xml verify`: 10 tests, five of them new, on Java 25 locally; the existing five unchanged.
- P2-CLIENT-001, in `crates/pp-cube-conformance/tests/example.rs`.
- By hand on 2026-12-06: the service built from this checkout, on a repository with a release of the executable assets, against Presto 0.296 from the image the engine tier pins, asked by a Java program through `MetricClient`. Paid by line came back as `[[LIABILITY, 3400.0], [MOTOR, 5450.0], [PROPERTY, 300.0]]`; by month for motor as three rows with times `2026-03-01T00:00:00`, `2026-05-01T00:00:00`, `2026-06-01T00:00:00`; a metric counted over time without a period was refused as `NO_IMPLEMENTATION` with `period_required`; an unknown dimension as `UNKNOWN_DIMENSION` at `dimensions[0]`; a version that is a path failed as `RELEASE`; the eight metrics were listed and a definition read.

## Not verified

- TLS and a token from Java against this service. The builder is the compile client's, which the example of the repository uses over TLS with a token.
- Java 11, the version the artifact is built for, locally; CI's `java-client` job builds on its own JDK.
- A runnable example: there is none for this client.

## Learned

- The protobuf plugin clears its output directory at each run; two contracts need `clearOutputDirectory` off.

## Open

- The owner asked on 2026-11-25 that clients come with runnable examples. This one does not yet.
