# Track 01 · Validate the entire candidate

[PR #140](https://github.com/edithatogo/healthpoint-rs/pull/140) added the
[manual caller](2026-12-28-local-maintenance.md) on public main at
`8cda4eb9da14334f5472034bea33eafedca81b52`. The
[read-only preview](https://github.com/edithatogo/healthpoint-rs/actions/runs/52270201923)
made the requested README edit. Native validation also produced two Python
bytecode files. The workflow reported success, but the candidate failed the
single-file requirement. It published no branch.

[Repository standards #723](https://github.com/edithatogo/repository-standards/pull/723)
prevents ordinary Python bytecode writes and rejects compiled files in
the final patch. Replaying the original three-file patch rejected both
compiled files. The README edit alone passed native validation and reversed
cleanly. This update changes both source references together. It retains the
same synthetic tests, dry-run defaults and owner-only branch controls.

After integration, repeat the same read-only request. Compare the full file
list and target bytes and verify reversal against the receiving commit. Keep
publication disabled for that check. No live responses or API calls are
needed. If the change must be reverted, keep previews read-only until the
unexpected byproducts are addressed.
