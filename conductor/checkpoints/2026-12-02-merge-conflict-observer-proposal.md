# Conflict observer: scoped foundation proposal

Status: prepared for draft shared-state review; native integration pending.

## Observer scope and exact source

This source-only/read-only observer is scoped to `edithatogo/healthpoint-rs` on
`main`, starting from `18de17db661cea66904e6a61c2ad6521c3105076`
(tree `0c3650eb906bc63f34509014df2c92fca1649c2a`). The retained census placed this repository in
the other-open-PR cohort; it is not a fresh claim that every PR is conflict-free.

Both the reusable workflow reference and its `standards_revision` select
`edithatogo/repository-standards@815472862ddc38564816363f1d7d98a9a83306dd`. The selected reusable workflow
has Git blob `8f05c4e0f48445c1c45da0027a9f3541a2dd49f2` and SHA-256
`6d88a693cd681cbe03b426679deb68c1b780948c87e8467931eca636a46c90a4`. Its actual job timeout is 12 minutes.

The caller grants only `contents: read` and `pull-requests: read`, with no
local checkout, caller steps or inherited secrets. The shared job checks out
fixed central source with credential persistence disabled. It may acquire
bounded public Git objects and construct at most two isolated proposals; it
does not write repository/PR source, merge, execute models or grant acceptance.
PR events, pushes to the actual default branch, eligible workflow wake-ups,
daily checks and manual invocation request reconciliation. The three-name loop
guard and serial concurrency are retained; pending events may be coalesced.

The caller passes actionlint 1.7.12, Zizmor 1.31.1 offline/pedantic, exact
canonical source/caller comparison and whitespace checks. The retained P8
qualification rejects 16 altered-source, permission, secret, execution,
timeout, event/serialization and checkout negative controls. These checks do
not replace the repository's native or protected checks. Published-head and
receiving-default-branch evidence are required before deployment is complete.
Rollback removes the new caller. No user-computer or upstream installation is
implied.

## Foundation task and ownership

This is a bounded infrastructure follow-up to Track 01. Existing domain, API, FHIR, MCP, export, licensing and release tracks retain their statuses and owners. The new checkpoint is the scope record; no existing track is marked complete.

The complete file lists for all 31 current open PRs were checked. Neither the new caller nor this checkpoint overlaps them. PR #112 and PR #113 both modify `conductor/state.json`; the additive state field is a draft shared change for their integration, not a replacement of their work. Every pre-existing state value and the historical latest-checkpoint pointer remains unchanged.

## Plan

- [~] Prepare the immutable caller and scoped state/checkpoint proposal.
- [ ] Integrate the additive state field with the current shared-file owners.
- [ ] Pass applicable protected native checks on the published head.
- [ ] Observe the receiving-main observer before reporting installation complete.

## Validation and boundaries

This is a draft shared-state proposal for the existing PR #112/#113 owners. Only the additive observer proposal field is introduced; all prior state values, including latest_checkpoint and historical validation claims, are preserved. The unchanged and proposed offline scripts/static-preflight.py both pass on Python 3.15.2. Cargo is unavailable in this preparation environment: the existing locked Rust fmt/check/test/clippy, MSRV 1.88, cargo-deny and platform checks remain required. Open issue #116 records existing RustSec debt; this proposal does not fix or dismiss it. Published-head native checks, shared-state integration and a receiving-main observer run remain required. No live Healthpoint call, real response, API key, registry publication or rights decision was performed.

Applicable instructions: `AGENTS.md`, `workflow.md`, `CONTRIBUTING.md`, `conductor.json`, `conductor/brief.md`, `conductor/state.json`, `conductor/tracks.md`, `scripts/static-preflight.py` and existing CI.
