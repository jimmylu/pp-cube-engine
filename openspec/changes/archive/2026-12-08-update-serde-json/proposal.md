# Proposal

## Why
The check of dependencies fails on `main`: two advisories were published for `serde_json` before 1.0.157, RUSTSEC-2026-0649 (deserializing a `RawValue` from a map skips validation) and RUSTSEC-2026-0650 (parsing a `Value` from untrusted input can overflow the stack). The lock file holds 1.0.154. Every pull request fails at that step until it moves.

## What Changes
- `Cargo.lock`: `serde_json` 1.0.154 to 1.0.157, and `pin-project-lite` 0.2.17, which was yanked, to 0.2.19. Both are within the versions the manifests ask for.

## Non-goals
- An exception in `deny.toml`: the fix is a patch release away.
- Any other update.

## Impact
No manifest changes and no behaviour of the project changes. The upstream planner is built against the newer `serde_json`.
