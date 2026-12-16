# Track 09 — Dependency maintenance

Status: final required checks pending

Primary delivery unit: repair dependency receiver #124 so that privacy scanner
PR #101 can qualify on the accepted dependency graph.

- [x] Diagnose #101/#124 and adapt RMCP 3.13 resource responses and ServerConfig.
- [x] Migrate maintained timestamps; preserve RFC 3339 and schema contracts.
- [x] Generate and review Cargo.lock with actual Cargo 1.88.
- [x] Confirm hosted/native generated locks are byte-identical.
- [x] Pass stable locked check and Clippy in qualification.
- [x] Pass unchanged cargo-deny advisories, bans, licenses, and sources.
- [x] Materialize hosted formatting and remove temporary qualification workflow.
- [x] Repair inherited Smithery secret-condition syntax with manual publication
  opt-in and the token retained at step scope.
- [ ] Pass the complete suite with the corrected server/discover request.
- [ ] Pass actual Rust 1.88 compilation.
- [ ] Pass final-head required platform/repository checks.
- [ ] Record review evidence and admit the receiver through normal gates.
- [ ] Refresh #101 and qualify its current head.

Initial qualification passed timestamp/schema and legacy protocol tests. The
discovery test sent discover; the SDK method is server/discover. The corrected
request preserves every resource/cache/error assertion.

Track 01's June evidence remains historical. The live #101 merge box observed
17 December says no approvals required, auto-merge enabled, and one required
supply-chain failure; do not infer a human-approval gate from historical state.

See [ADR 0010](../decisions/0010-maintained-timestamps-and-rmcp.md) and the
[current checkpoint](../checkpoints/2026-12-17-dependency-requalification.md).
