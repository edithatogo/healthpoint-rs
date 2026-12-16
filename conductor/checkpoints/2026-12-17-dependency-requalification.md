# Dependency requalification — 17 December 2026

## Scope and implementation

PR #101 at d6cdf2f9b71f1699cd1533c6fe999c97f8b5a240 passes its privacy scanner
but fails required supply-chain policy. Existing dependency PR #124 is now the combined dependency and privacy
receiver. Its initial SDK bump had three resource API compile errors and a
deprecated ServerInfo alias.

The repair uses exact RMCP 3.13, ServerConfig, complete-list constructors, and
ReadResourceResponse with private zero-millisecond cache hints. Jiff replaces
Chrono in provenance/export timestamps, retaining RFC 3339 and date-time schemas.
Synthetic actual-binary tests cover legacy and discovery lifecycles.

The inherited Smithery workflow directly referenced secrets in an if condition,
which GitHub rejects. The empty-token check now occurs inside the existing
publish-step shell. Manual publish=true opt-in and step-scoped token handling
remain; no publication was performed. No security policy or release version
was changed.

## Native evidence

Official standalone Cargo 1.88 generated the targeted lock updates. Its archive
was SHA-256 verified against the official 1.88 distribution manifest:
856962610ee821648cee32e3d6abac667af7bb7ea6ec6f3d184cc31e66044f6b.

Cargo.lock SHA-256:
c25424a2ef76fdb9e8b941e51e0741071d0178616fc29f83ce39ddf5fe68c413.

All 258 selected registry checksums match the index. Declared dependency MSRVs
do not exceed 1.88; 45 packages omit rust_version metadata, so actual compilation
remains mandatory. All workspace crates declare 1.88. Chrono/timezone dependencies
are absent. Locked offline workspace metadata, static preflight, eight generated
schemas with no diff, JSON/TOML/YAML syntax, whitespace, and the Smithery
empty-token guard passed locally. No native compilation/test pass is claimed.

## Hosted qualification

Run https://github.com/edithatogo/healthpoint-rs/actions/runs/49915164153
at c2b442dab893d7830c03742b79e6379e3cd104c5 generated the identical lock and
formatted source bytes. Emitted SHA-256 digests were checked before integration.

- Stable locked workspace check and Clippy with warnings denied: passed.
- Timestamp/schema and legacy stdio regression tests: passed.
- Discovery regression: failed because the test requested discover instead of
  the SDK's server/discover. The literal is corrected; assertions are retained.
- Actual Rust 1.88 compilation: skipped after that test failure; still required.
- Unchanged cargo-deny: advisories, bans, licenses, and sources all passed.

The complete test suite is not yet claimed as passing. The temporary workflow
is removed after materializing the lock and formatting; normal locked CI must
validate the final commit.

## Actual merge gate and next step

The live #101 merge box observed on 17 December says No approvals required,
auto-merge enabled, and one required failing supply-chain check. June protection
records are historical and do not override this current observation.

Finish required final-head platform, Rust 1.88, security and privacy checks, record
code review evidence, and admit #124 through normal gates. Verify the accepted
lock and exact scanner blob on main before closing #101 as superseded. Preserve
#101 until that verification; existing access/licensing boundaries remain.

## Privacy baseline consolidation

The receiver includes .github/workflows/privacy-secrets.yml copied unchanged from
#101 head d6cdf2f9b71f1699cd1533c6fe999c97f8b5a240, Git blob
f0264db28b6ccffc82366f6f1e6f771f83fb5c18. The shared scanner pin, checkout pin,
contents-read permission, no-persisted-credentials checkout, and default repository
profile are unchanged. The combined unit reaches #101's intended outcome after
one main admission, avoiding a second sequential qualification cycle. Its privacy
check must pass on the combined head; historical source-PR success is insufficient.

## Inherited cache-action reference repaired

The combined head's macOS bundle job stopped during action resolution because
Swatinem/rust-cache@v3 does not exist:
https://github.com/edithatogo/healthpoint-rs/actions/runs/49923438984/job/153867878627

Both Smithery cache steps now use the official v2 tag's exact commit
d1527c8f67ef9af357290475d4af4b0fab8f12e0, also observed in the repository's earlier CI.
No check, scanner, or publication policy changed. Final-head checks remain required.
