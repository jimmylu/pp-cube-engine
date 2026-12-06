# Design

## One release is everything

`compute` takes a snapshot: the binding file and the Cube model of one release. A plan made on the binding file of a release is compiled on the model of the same release, so the member a plan names is the member the model has. Reading both from one place under one version is what makes that hold without a check at every query.

## Held to its record

Opening a release reads its record, its binding file and its model, and compares: the manifest's digest with the record's, the binding file's digest with the record's, and the digest of the assembled model with both. The repository is a directory or a bucket that others can write to; a file changed after the release would otherwise change answers without a release. The manifest is read first because it is written last: without it the release is not complete.

This costs one assembly of the model at opening and nothing at a query.

## The crate above the plan

Planning stays without the kernel and without IO. This crate is where the plan meets the kernel, the engine and the repository, and it adds no rule about metrics: which implementation answers is decided before it. A second crate keeps the first one a function.

## Engines as a trait

`compute` needs two things of the engines: the dialect of a data source, to compile for, and the rows of a compiled statement. `Connections` gives both. The tests give a stand-in that answers as Presto and as Druid write their rows, so the shaping of an answer is tested without an engine, and the engine tests show the stand-in was honest.

## An order

Without an order the rows of two engines, or of one engine on two days, differ. The plan now orders by time and then by the dimensions as asked. It is in the plan, not in this crate, because it is part of what is asked of the kernel and belongs to the golden of a plan.

## One form of an answer

- Columns by the caller's ids. The member of a view never leaves the layer: the same query answered by another implementation has the same columns.
- A time as `2026-01-01T00:00:00`. Presto writes a space and fractions, Druid an instant with a zone; both are the start of the span in the query's time zone, and a caller should not have to know the engine.
- The metric as a number. Presto writes a decimal as text. Converting to a float loses digits beyond fifteen; a metric that needs more is a later question, noted.
- Rows the statement was not compiled to return are refused, not passed on: a missing column, a short row, a time that is not one.

## The basis

What a reader needs to say afterwards what a number was: the release and its digests, the metric and its version, the implementation with its definition and its differences from the primary, the considered list from the plan, the query and the Cube query, and the statement by the kernel's fingerprint and the digest of its SQL.

The SQL is not in it. It can be compiled again from the Cube query and the release, and the digest says whether that gave the same text. Parameters are the caller's own filter values, which the query in the basis already holds.

The design says a number is returned only after its basis is recorded. Here the basis is returned with the number and kept nowhere. Keeping it needs a store and an identity for an execution, which come with the service.

## Limits

The engine is asked for at most the query's limit, or 50000 rows. One more is an error of the execution, not a truncated answer.

## Failures

Each step has its kind: refused, release, no connection, compile, execute, answer. An engine's failure is the kind `pp-semantic-execute` gives and nothing the engine wrote. The tool prints a refusal as JSON on the error stream, since a caller of the tool is often a program.
