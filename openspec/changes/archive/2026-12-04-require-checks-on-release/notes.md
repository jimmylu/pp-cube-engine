# Notes

## Done

- A release takes, verifies, keeps and records the report of the data checks, and requires it on request.

## Verified

- `cargo test -p pp-semantic-release`: 8 tests, with P1-REL-007 and P1-REL-008.
- `cargo test -p pp-semantic-check`: a release built from a report the checks wrote.
- The release record's golden changed by one line, `"checks": null`.

- By hand on 2026-12-04, with the reports `ppcube-check run` wrote on a real Presto 0.296 for the same asset files: the report with 17 passed releases with `--require-checks` and is kept byte for byte; the one with a failure is refused; after one asset file changed, the passing report is refused as of other files.

## Not verified

- Nothing known. The engine run and the release were two steps on the same files, not one script.

## Learned

- The digest over all asset files makes a report stale on any change. Strict, and simple to explain.

## Open

- When requiring becomes the default.
- Whether a report should be held to an age, or to days it must cover.
