# ADR 0010 — Maintained timestamps and RMCP 3.13 resource responses

Date: 2026-12-17 (Australia/Brisbane)
Status: implemented; final required checks pending
Track: [09 — Dependency maintenance](../tracks/09-dependency-maintenance.md)

## Context

The privacy scanner PR #101 passes its own scanner check but cannot satisfy the
required supply-chain check with the current dependency graph. Existing RMCP
upgrade PR #124 is the dependency receiver. Its three compile errors come from
the RMCP 3.13 list-result fields and resource-response envelope; the SDK also
deprecates the ServerInfo alias. Updating the SDK alone leaves Chrono and other
advisory-affected dependencies in the graph.

## Decision

Keep RMCP exactly at 3.13.0 for this qualification. Use ServerConfig, constructor
methods for complete resource lists, and ReadResourceResponse for resource reads.
Explicitly mark directory resource responses private with a zero-millisecond
cache lifetime. RMCP shapes the legacy initialized protocol response without the
new envelope fields. Exercise the actual stdio binary in both 2025-11-25
initialize and 2026-07-28 discovery modes with synthetic fixtures.

Remove Chrono from direct dependencies, Schemars features, and RMCP default
features. Represent source and export instants with Jiff Timestamp using only
std and serde features. Emit RFC 3339 strings and retain the JSON Schema
string/date-time contract. Generate the lockfile using Cargo and qualify the
current TLS, URL, JSON, Serde, Tokio, and pin-project-lite versions under the
unchanged cargo-deny policy.

## Compatibility and limits

Changing the two public timestamp fields from chrono::DateTime<Utc> to
jiff::Timestamp is a Rust source/API change. Callers constructing these fields
must migrate; this needs release-version review before a new crate publication.
This PR does not publish a crate or alter the workspace version.

The export-manifest v1 JSON field names and date-time schema remain. Regression
tests cover existing UTC and nonzero-offset RFC 3339 inputs, nanoseconds,
round-trips, and actual generated schemas. Output is normalized to UTC with Z,
including CSV and string-row exports, rather than preserving input spelling.
The tests do not claim every historical Chrono parsing edge case is equivalent.

No live Healthpoint requests, API credentials, access-policy changes, advisory
ignores, or branch-protection changes are part of this work.

## Evidence required before acceptance

- Locked workspace check, tests, and Clippy; formatting; Rust 1.88 compatibility.
- Required Linux/macOS/Windows CI and existing metadata/synthetic/secret checks.
- cargo-deny under the existing deny.toml, without new ignores.
- Record current-head review evidence and follow the repository's actual merge gates.
- The exact privacy workflow from #101 is included in the combined receiver and
  must pass on its current head. Verify its exact blob and the accepted lock on
  main before closing source #101 as superseded.

API references: [RMCP 3.13 server handler](https://github.com/modelcontextprotocol/rust-sdk/blob/rmcp-v3.13.0/crates/rmcp/src/handler/server.rs),
[model and cache hints](https://github.com/modelcontextprotocol/rust-sdk/blob/rmcp-v3.13.0/crates/rmcp/src/model.rs),
[resource response envelope](https://github.com/modelcontextprotocol/rust-sdk/blob/rmcp-v3.13.0/crates/rmcp/src/model/mrtr.rs).
