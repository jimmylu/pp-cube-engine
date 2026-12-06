# Design

## The assets are the executed ones

The line `claims` holds the assets the execution cases are on: one view on four datasets, eight business metrics. Their tables are tables of the example's warehouse, and a test already holds the warehouse's rows to the fixture those cases run on. So the answers the example expects are answers that were worked out by hand and run on three engines, not numbers made for the example. A test holds the copies equal.

## The release is in the store, not made at run time

A publisher writes a release to shared storage once; services read it. The example shows that state: `releases/2026-12` and `models/2026-12` are committed as `ppcube-release` wrote them. Releasing at run time would need the Rust toolchain on the machine that runs the example, which so far needs Docker and a JDK.

A committed generated file can go stale. A release is a function of its assets, so a test builds it again and compares byte for byte, and also that nothing else lies in those two directories. Changing an asset without releasing again fails that test, and says which file.

## One storage, two services

The metric service mounts the same directory the compile service reads its models from. The compile service therefore also offers `claims/2026-12`, which costs nothing and shows what the design says: a release is a model version to the one and a release to the other.

## The service as shipped

The example's metric service is the image's other binary with the arguments of `deploy/metric-service.yaml`; a test holds the arguments to the manifest, as for the compile service. Its connection file names the warehouse of the example's own network over plain HTTP without an account's secret, and says in a comment what a real one has instead. The service's own listener is encrypted and asks for the token, as shipped.

## What the portal does with each result

- An answer: compared with the expected rows, columns and implementation; the basis is printed in short, since keeping it is the point of having one.
- A refusal: the example states the code, and the place or the reason, and what a portal does next. A year to date without a period and a dimension the release does not have are the two a real portal meets first.
- A failure of a step is never expected: it fails the run with its kind.

## Only the Java back end

The Python back end is given no address of the metric service and asks nothing of it. The summary's first line, which a test holds equal in both back ends, is unchanged; the metrics have a line of their own.

## What it cannot show

Row-level rules. The service does not know who asks, so every caller with the token sees what the service's engine account sees. The example says so where a reader would look for it, and keeps the users with rules on the compile service.
