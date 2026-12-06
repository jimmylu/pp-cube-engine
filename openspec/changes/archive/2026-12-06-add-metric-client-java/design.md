# Design

## One artifact, two clients

A back end that asks metrics today also compiles Cube queries with the same artifact, the same gRPC version and the same way of connecting. A second artifact would be a second version to keep in step for nothing. `MetricClient` sits beside `CubeEngineClient`; the artifact is not renamed, though its name speaks of the engine only.

The stubs of both contracts are generated into one directory by two runs of the same plugin. The second run must not clear what the first wrote; a test reads the build for that.

## The existing client is left alone

`MetricClient` repeats about forty lines of `CubeEngineClient`: the builder and the bearer token. Sharing them would change a client that callers use, in a change that is about another one. Reworking is collected and done once, by the repository's rule; noted as a follow-up.

## Three ways not to get an answer, as three types

The service keeps a refusal and a failure apart from an error of the call. The client keeps that: `MetricRefusedException` (the same query is refused again: correct it), `MetricFailedException` (a step failed: perhaps try again, perhaps report), and gRPC's own exception for the call. A caller that catches one of them knows what to do without reading a message.

Both are unchecked, as `CompileRefusedException` is: a back end usually handles them in one place.

## What a newer service says

An enumeration value this client does not know becomes `UNKNOWN`, of the same exception. A refusal stays a refusal. The alternative, an `IllegalStateException`, would turn a service that learned a new reason into a client that crashes.

A response with no case of its `oneof` set is not read as an empty answer; that is a state error.

## Plain values

A cell is a `String`, a `Double`, a `Boolean` or `null`: what a row of a result set holds in Java, with no type of the contract in a caller's code. The metric is always a `Double`. The lists are unmodifiable.

The basis, the plan and a definition stay JSON text, as in the contract. A back end keeps the basis with the number it shows; it rarely reads it.

## The deadline

Fifteen seconds suit a compilation. A computation waits for an engine, which the service allows sixty seconds by default; the client's default is ninety, so that the service's own timeout is what a caller sees, as a failure of execution with its reason, and not a deadline that says nothing.

## Held to the contract by a test in Rust

The repository's scenarios are named by Rust tests. One reads the contract and the client's source: every refusal code and every failure kind of the contract has its `case` in the client, every call is made, and the build generates from the contract of the checkout. A value added to the contract without the client fails that test, in the pull request that adds it.
