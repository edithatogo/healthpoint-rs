# Track 09 — Dependency maintenance

Status: qualification pending

Primary delivery unit: repair the existing dependency receiver #124 so that
privacy scanner PR #101 can subsequently qualify on an accepted dependency graph.

- [x] Diagnose the exact current CI failures in #101 and #124.
- [x] Prepare RMCP 3.13 resource-response compatibility.
- [x] Prepare maintained timestamp migration and synthetic regression tests.
- [ ] Generate and review the Cargo lockfile from the proposed manifests.
- [ ] Pass stable locked check/test/Clippy and Rust 1.88 check.
- [ ] Pass unchanged cargo-deny policy.
- [ ] Pass all required platform and repository checks on the final head.
- [ ] Obtain the required independent review and admit the dependency receiver.
- [ ] Refresh #101 and qualify its current head.

Historical Track 01 completion records describe June 2026 evidence. They do not
establish December 2026 dependency acceptance. See
[ADR 0010](../decisions/0010-maintained-timestamps-and-rmcp.md) and the
[current checkpoint](../checkpoints/2026-12-17-dependency-requalification.md).

The temporary read-only qualification workflow generates candidate lock/source
bytes for review when the local Rust environment is unavailable. It cannot write
the repository and does not replace the existing locked CI or supply-chain gate.
Remove it after applying the generated candidate bytes.
