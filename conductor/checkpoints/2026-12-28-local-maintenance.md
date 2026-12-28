# Track 01 · Owner-dispatched maintenance

28 December 2026 · Public main at `688b290951b1fb438b8702e68b0e466132c3628d`.

[PR #139](https://github.com/edithatogo/healthpoint-rs/pull/139) landed the observer pin.
The [observer](https://github.com/edithatogo/healthpoint-rs/actions/runs/52261669848)
and [CI](https://github.com/edithatogo/healthpoint-rs/actions/runs/52261668695)
passed on the receiving commit. The [previous checkpoint](2026-12-27-observer-pin.md)
records its original scope. The observer still has read-only access.

The separate [local maintenance workflow](https://github.com/edithatogo/repository-standards/blob/a5f4bb000798775117aa7d6b9354da4fbdaf5738/docs/local-agentic-maintenance-standard.md)
runs only on a manual request from the owner on the public default branch.
Use public code and synthetic fixtures only. Never provide API responses,
credentials, traces or personal information. The standard Linux runner uses
a local model. The first run should preview the patch with writes disabled.

Three synthetic release-source tests, Rust formatting and the workflow lint
passed on the proposed caller at `fb618bcefa2803e69932b61bb9af119eb2b5883d`.
Inspect the hosted checks and compare the preview patch with its assignment.
Only a separate owner request with the preview switch off and branch writing
enabled may publish a fresh candidate branch. Existing review and merge rules
apply. No live API validation, release or licence decision is part of this
change. Revert the caller and this checkpoint together to retire the option.
