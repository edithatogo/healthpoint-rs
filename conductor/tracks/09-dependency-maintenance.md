# Track 09 — Dependency maintenance

Status: dependency/privacy delivery accepted; Smithery validation follow-up pending

Primary delivery unit: qualify the dependency graph and privacy baseline in
combined receiver #124. It includes source PR #101's exact unchanged workflow.

- [x] Diagnose #101/#124 and adapt RMCP 3.13 resource responses and ServerConfig.
- [x] Migrate maintained timestamps; preserve RFC 3339 and schema contracts.
- [x] Generate and review Cargo.lock with actual Cargo 1.88.
- [x] Confirm hosted/native generated locks are byte-identical.
- [x] Pass stable locked check and Clippy in qualification.
- [x] Pass unchanged cargo-deny advisories, bans, licenses, and sources.
- [x] Materialize hosted formatting and remove temporary qualification workflow.
- [x] Repair inherited Smithery secret-condition syntax with manual publication
  opt-in and the token retained at step scope.
- [x] Pin the inherited unavailable Smithery cache reference to the official v2 commit.
- [x] Remove the Windows package script's external zip dependency and qualify
  archive layout with synthetic builds through the existing bundle validator.
- [x] Select cargo +1.88.0 explicitly in the MSRV job despite the stable toolchain file.
- [x] Pass the complete suite with the corrected server/discover request.
- [x] Pass actual Rust 1.88 compilation.
- [x] Pass final-head required platform/repository checks.
- [x] Record review evidence and admit the receiver through normal gates.
- [x] Pass the copied privacy scanner on the combined receiver head.
- [x] Verify the accepted lock and exact scanner blob on main, then close #101
  as superseded; retain the source PR until that verification.

Initial qualification passed timestamp/schema and legacy protocol tests. The
discovery test sent discover; the SDK method is server/discover. The corrected
request preserves every resource/cache/error assertion.

Track 01's June evidence remains historical. The live #101 merge box observed
17 December says no approvals required, auto-merge enabled, and one required
supply-chain failure; do not infer a human-approval gate from historical state.

See [ADR 0010](../decisions/0010-maintained-timestamps-and-rmcp.md) and the
[current checkpoint](../checkpoints/2026-12-17-dependency-requalification.md).

Privacy source: #101 head d6cdf2f9b71f1699cd1533c6fe999c97f8b5a240,
workflow blob f0264db28b6ccffc82366f6f1e6f771f83fb5c18. Scanner pins, repository profile,
contents-read permission, and no-persisted-credentials checkout are unchanged.

## Accepted delivery and Smithery follow-up

Receiver #124 merged as 703073f5f8f546bc5a3459233ec484048de473ee with all
required checks and the privacy scanner passing. The exact lock and scanner were
verified on main; source #101 is closed with its branch preserved.

- [x] Reproduce the Windows Unix-mode assumption and retain Unix enforcement.
- [x] Pass five native platform prerequisite regressions and static checks.
- [x] Qualify a clean pinned CLI environment: upstream 39c150d5, HTTPX 0.29.0,
  compatible MCP SDK 1.30.0 and Python 3.13.
- [x] Qualify the real synthetic protocol after moving the locked build before
  the validator response timeout; capabilities, ping and error handling pass.
- [ ] Qualify final hosted Smithery platform and protocol jobs.
- [ ] Pass normal required checks and admit the scoped follow-up.

See the [follow-up checkpoint](../checkpoints/2026-12-17-smithery-validation-followup.md).
