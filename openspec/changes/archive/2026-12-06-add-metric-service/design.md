# Design

## A process of its own

The compile service says of itself that it never executes SQL, and it holds no credential of an engine. Callers and reviewers rely on that: a fault in it cannot reach a warehouse. A service that executes has connections and secrets and a larger surface. Put into the same process, it would have ended that promise for every caller of the compile service, also those who never ask for a metric.

So the metric service is a second process. It embeds the kernel as a library, as the command line does, and does not call the compile service: a call would add a hop, and the model a release wrote would have to be the one the other service has loaded, which nothing guarantees.

The cost is a second deployment and a host written twice: listener, TLS, token, health, drain. About two hundred lines, copied in shape from the compile service and not shared. Sharing would tie the two together again through a third crate; it can be done when both hosts have stopped moving.

## The service adds no rule

A request is read, the release is found, and the query goes to `pp-semantic-compute`. What comes back is that crate's answer, refusal or failure, as messages. Which implementation answers, what a refusal is, what an answer looks like: all decided below the service, and tested there without a network.

## Three results, none of them an error of transport

- An **answer**.
- A **refusal**: the caller can correct the query. Its code is an enumeration, so a client acts on it without reading words.
- A **failure**: the query is fine and a step failed. Its kind is the step.

A gRPC status is kept for the call itself: no token, no release in the request, too many computations at once. A client library can then treat a status as "try again or fix the call" and never has to parse a status message to learn that a metric does not exist.

## What is typed and what is JSON

Rows are typed: columns with a kind, cells of text, number, boolean or null. That is what every caller reads, and where a wrong type costs most.

The basis, the plan, the considered implementations and a metric's definition travel as JSON, the documents the libraries already write. They are read by people and tools more than by code, they are still growing, and a message for each would fix their shape before it has settled. A field can become a message later; the reverse breaks callers.

## Names before paths

A business line and a version arrive in a request and become parts of keys in the repository. `Snapshot::open` joined them without looking. From the command line that read the caller's own files; from a request it would read whatever the process can. It now takes only names a release can have, by the two checks the release tool applies when it writes, before any key is built. The check is in the library, so every caller has it.

## Releases opened once

A release never changes, so one that was opened is kept and not read again. The number kept is bounded; the one opened first makes room. A release that cannot be opened is not remembered as missing: it may be half written now and complete in a minute.

Nothing watches the repository. A new version is found when it is first asked for, which is enough while a request names its version.

## A bound, not a queue

Computing blocks: files, the planner, an engine. Each computation runs off the request's thread, and no more run at once than the host allows. One more is refused at once with `RESOURCE_EXHAUSTED`. A queue would hold callers for as long as an engine takes and hide that the service is at its limit. `Check` and the definitions need no engine and are not counted.

## A token admits; it does not identify

The token is the compile service's: one secret from a file, compared without a shortcut. It says a caller may ask. It does not say who asks, so the service cannot scope rows or metrics by caller, and it does not pretend to: every caller with the token sees what the engine account sees. Identity is its own change, with the decision of where permissions come from.

## The log

One line a request: the call, the release, the request's id, the outcome, the time. No query and no value, since a filter's value can be personal data. A release's names and a request id are written by the caller, so they are logged only when they are plain names; otherwise the field is empty.
