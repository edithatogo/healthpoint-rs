# Dependency requalification — 17 December 2026

## Scope and diagnosis

- Inbox PR #101 head d6cdf2f9b71f1699cd1533c6fe999c97f8b5a240:
  eight checks passed; required Supply-chain policy failed on dependencies.
- Existing dependency PR #124 head 6c373d60c65fca8cc1149d8c536f2fbf4e5aeabb:
  RMCP 3.13 introduces resource list fields, a resource response envelope, and
  the ServerConfig replacement for ServerInfo.
- #124 is the receiver for the compatibility fix and dependency migration.
  #101 remains a scoped privacy-workflow change.

## Candidate changes

The candidate uses maintained Jiff instants, explicit date-time schemas, RMCP
3.13 response constructors, private immediately-stale resource cache hints, and
synthetic wire tests for both protocol lifecycles. Existing security policies,
locked CI, review gates, access/licensing limits, and release version are retained.

## Validation status

Source inspection and git diff --check passed for the initial implementation.
Local Rust execution was unavailable after workspace reconnects; downloads did
not complete and the shared filesystem reached capacity. A temporary read-only
hosted workflow is used to generate a real Cargo lockfile, format the candidate,
and exercise the qualification commands. No Rust pass is claimed at this stage.

Acceptance requires final-head Linux/macOS/Windows CI, Rust 1.88 compatibility,
unchanged cargo-deny, and independent review. The historical June 2026 validation
list in state.json is retained as historical evidence, not current acceptance.

## Follow-up

Review and apply the generated lock/source bytes, remove the temporary workflow,
record exact final-head qualification, and refresh #101 only after the dependency
receiver is admitted. See Track 09 and ADR 0010.
