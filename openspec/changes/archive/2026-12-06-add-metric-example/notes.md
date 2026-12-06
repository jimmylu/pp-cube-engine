# Notes

## Done

- The example asks governed metrics: a business line and its release in the store, the metric service in the compose file, five questions in `portal.json`, the Java back end asking them through `MetricClient`.

## Verified

- `examples/insurance-analytics/run.sh` by hand on 2026-12-06, at its first run: the image built from this checkout, the compile service, the metric service and Presto 0.296 in containers. The 23 questions of the compile service passed as before. Of the five by business metric, three were answered as expected (paid losses by line 3400, 5450, 300; indemnity severity in 2026 3000, 2250, 300; motor by month 500, 4000, 250 in March, May and June), each with its implementation, what it computes, the release and the statement's fingerprint; two were refused as expected (`NO_IMPLEMENTATION` with `period_required`, `UNKNOWN_DIMENSION`). `example: PASSED`.
- P2-CLIENT-002: the committed release equals a release of the assets byte for byte; the questions are planned or refused as stated; two expected answers equal executed cases; the service's arguments are the manifest's.

## Not verified

- The Python run locally. It is not changed but for a third container that starts beside it; CI's `python-example` runs it.
- The third expected answer, motor by month, against an executed case: there is none by month for one line. It was seen on the engine, here and in the client's change.

## Learned

- A release committed beside its assets is cheap to keep true: one test, since a release is a function of its files.
- The evidence line of the `java-example` check counts the first summary line only; the line for metrics is in the run's output and not in the evidence. Counting it is a harness change.

## Open

- Whether the example should show a second implementation of a metric, and the choice between two.
