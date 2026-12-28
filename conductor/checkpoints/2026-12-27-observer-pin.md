# Track 01 · Conflict observer source check

27 December 2026 · Candidate for public `main` at `ac04d3bce210f49b015713c38a5b4aeb4e4a1b49`.

[Run 51934091748](https://github.com/edithatogo/healthpoint-rs/actions/runs/51934091748)
passed on that base using the [original observer](2026-12-02-merge-conflict-observer-proposal.md).
It established a working schedule for the previous pin. Review the new pin
separately. The [preceding checkpoint](2026-12-17-smithery-validation-followup.md)
retains the Smithery and release work.

Both caller references now select [repository-standards at f94e23c](https://github.com/edithatogo/repository-standards/blob/f94e23c96bc1a5804a15a0c13d718cc304c72c40/.github/workflows/reusable-merge-conflict-reconcile.yml).
The reusable job matches the input revision to the loaded workflow before
checkout. It runs in an isolated Python 3.15.1 environment. Its Git blob is
`d63877df190fcf1fc0ab3e91d91c70144d552582`. Its SHA-256 is
`742ec8df3eca6ccb9685eab3995240d61cd003f0597d277c05e56e9ebff90653`.

The two source literals are the only workflow changes. Preserve the read-only
token, disabled cache, completion triggers, timing, 12-minute job limit and
two-proposal bound. No Healthpoint requests, customer data, model execution,
write permission, registry submission or release decision are involved.

## Local verification

- The old first step accepted a different 40-character input. The new step
  accepted the matching input and rejected seven mismatches in local Bash
  fixtures. The pinned source passed 92 Python 3.15.1 control tests.
- `actionlint.kjanat.dev 1.17.1` passed. Upstream actionlint 1.7.12 does not
  understand the existing `cache-mode` key. Keep the explicit cache limit.
- Rust 1.101.0 on Linux x86-64 passed formatting, locked offline workspace
  checks, Clippy for all targets with warnings denied, and all 27 workspace
  tests. Cargo separately warned about unused manifest fields and dependencies.
- Three release-source fixture tests passed, the eight regenerated schemas
  were unchanged, and the CLI rendered synthetic services.

Before acceptance, require current native checks and review. After normal
integration verify the receiving workflow source, revision and result. A
proposal run alone cannot establish that outcome. Revert this change as one
unit to restore the previous paired pin and state.
