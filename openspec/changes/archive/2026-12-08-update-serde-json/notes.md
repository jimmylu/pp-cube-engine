# Notes

## Done
- `serde_json` 1.0.157 and `pin-project-lite` 0.2.19 in the lock file.

## Verified
- `cargo deny check advisories`: ok, where it reported RUSTSEC-2026-0649 and RUSTSEC-2026-0650 before.

## Learned
- The check of dependencies reads advisories as they are published, so `main` can start failing without a commit. It was found while delivering another change, and is delivered by itself.
