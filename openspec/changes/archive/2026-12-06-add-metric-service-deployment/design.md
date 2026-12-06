# Design

## One image, two binaries

The owner's choice. One build, one signature, one digest to verify, and a release workflow that does not change. The cost is that the image of the compile service now holds a binary that can execute SQL. It does not run there: a container runs one process, the entry point is still the compile service, and what makes the metric service dangerous to hold, the connection file and the engines' secrets, is given to the other deployment only. The promise of the compile service is about what its process does and holds, and that is unchanged. The two manifests share an image and nothing else, and a test holds that the compile service's manifest names no connection file and not the other's secret.

## A second port, for probes

The gRPC port is encrypted beyond loopback, and a Kubernetes gRPC probe does not speak TLS. The compile service answers its probes on a metrics port; the metric service does the same. The endpoint is plain HTTP without a token, so it must say nothing worth protecting: its labels are the call and the outcome, both from fixed sets. A release, a metric or a query as a label would put what callers write into a place nobody guards, and would also grow without bound.

## What is counted

Calls by how they ended: `ok`, `refused`, `busy`, `unauthenticated`, and the step of a failure. These are the outcomes the log already names, so a count and a log line of the same request agree. `busy` and the pair computing and limit tell an operator the one thing to act on: replicas are at their bound. Durations are not counted yet: a computation's time is the engine's, which has its own metrics; a histogram can be added without changing what is there.

The gauge of computations is read from the semaphore that bounds them, not counted beside it, so it cannot drift from the bound it reports on.

## The manifest's numbers

The engine's timeout is in the connection file (60 s), the drain is longer than it (75 s), and the grace period longer than the drain (90 s): a query that is running when a replica is told to stop can finish, and the pod is not killed while it does. A test reads the three and holds the order. The compile service's 30 and 45 would have cut such a query off.

The connection file is in a ConfigMap, since it holds no secret, and names files of the secret. So the manifest shows by example what the service enforces: the file with a secret in it would not start.

## Held to the binary

As for the compile service, a test starts the service with exactly the arguments of the manifest, changing only where paths and ports point. An option the service does not have cannot be written into the manifest unnoticed. The same test connects over TLS with the token, asks the probe's path, and stops the process with the signal Kubernetes sends.

## Stopping

On the signal the service reports not serving, tells its callers, lets running requests finish and exits. Tried by hand with a Java client that held an idle connection: the service exited at once, and cleanly. A peer that neither closes nor answers keeps it until the drain ends; then the process exits with an error, and the orchestrator's grace period is behind that. This is tonic's graceful shutdown as the compile service uses it.
