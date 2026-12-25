# Smithery validation follow-up — 17 December 2026

## Accepted dependency and privacy delivery

Receiver #124 merged normally as 703073f5f8f546bc5a3459233ec484048de473ee.
Its tree matches reviewed head dabf9db64450c3823907c1321f9875f48d00a6a7.
All eight required checks and the copied privacy scanner passed, including the
three native workspace test jobs and explicit Rust 1.88 compilation. Source #101
is closed as superseded and its original branch remains intact.

Main 70371ef22c9220b3f6ef85f3a993147166522d7c retains Cargo.lock SHA-256
c25424a2ef76fdb9e8b941e51e0741071d0178616fc29f83ce39ddf5fe68c413 and privacy
workflow blob f0264db28b6ccffc82366f6f1e6f771f83fb5c18. That main is the base of
this focused follow-up; Rust dependencies and the privacy workflow are unchanged.

## Observed failures and repair

- The Windows bundle built successfully, then its static checker rejected
  scripts/package-mcpb because Windows stat does not expose Unix execute bits.
  [Hosted failure](https://github.com/edithatogo/healthpoint-rs/actions/runs/49930423136/job/153892221032).
  The checker now requires a regular file on all platforms and retains the
  execute-bit check on Unix. Windows still builds the package through Bash.
- The external MCP validator failed at import because it omits HTTPX from its
  declared dependencies. [Hosted failure](https://github.com/edithatogo/healthpoint-rs/actions/runs/49930423136/job/153892221065).
  A clean Python 3.13 install reproduced that exact failure.
- After HTTPX installation, the same clean probe exposed an incompatible SDK-2
  import: streamablehttp_client was removed. The validator's existing SDK
  dependency is therefore pinned to the compatible 1.30.0 release.
- The upstream validator explicitly requires Python >=3.10,<3.14. The validator
  job now selects Python 3.13; its unrelated bundle jobs retain Python 3.15.
- A real cold synthetic run then timed out during initialization because Cargo
  compilation consumed the validator's response deadline. The wrapper now builds
  healthpoint-mcp with --locked before starting the validator, then invokes
  cargo run --locked with the explicit repository manifest. The protocol timeout
  and all protocol assertions remain unchanged.

The pinned direct installation inputs live in
scripts/requirements-mcp-validation.txt: validator commit
39c150d5f91792bac95893c5ca695fa11d3c887f, HTTPX 0.29.0 and MCP SDK 1.30.0.
CI, local help and installation guides use this same file. The upstream
[package metadata](https://github.com/RHEcosystemAppEng/mcp-validation/blob/39c150d5f91792bac95893c5ca695fa11d3c887f/pyproject.toml)
and [HTTP transport imports](https://github.com/RHEcosystemAppEng/mcp-validation/blob/39c150d5f91792bac95893c5ca695fa11d3c887f/mcp_validation/core/http_transport.py)
provide the compatibility evidence.

## Native qualification

The new platform regression reproduced the old Windows failure. Five tests now
pass under Python 3.13, covering missing files, directories, Windows script
acceptance, Unix rejection without execute bits, and Unix executable acceptance.
The workflow runs them in the protocol job and each bundle job. Native Unix
permission tests are explicitly skipped on Windows and executed on Linux/macOS.

Smithery static checks, metadata preflight, eight generated schemas without a
diff, shell syntax and whitespace checks passed. A second fresh Python 3.13
environment installed only the pinned direct inputs and their resolved
dependencies; pip check and mcp-validate --help passed. Earlier failed install
probes are retained as evidence and are not counted as passes.

The fixed wrapper passed actual synthetic validation using Rust 1.97.1. Its
separate locked build took 54.19 seconds; validation then completed in 12.97
seconds with protocol, capabilities (10 tools, 2 prompts, 3 resources), ping and
invalid-method error handling passing. No Healthpoint live request or credential was used.
The tool's optional registry lookups could not resolve external package hosts in
the native environment; those warnings do not establish registry package checks.

Final hosted Smithery platform/protocol jobs remain to be qualified. The repaired
Windows bundle/static job and actual protocol validator must pass on the final
published head along with all required checks before admission. Existing Unix
validation, scanner controls and manual publication gates remain in force.

## Independent review

A separate reviewing agent examined the platform guard, exact dependency pins,
workflow filters, install guidance and locked prebuild wrapper. The initial
version-drift finding was corrected with the shared requirements file. The final
review found no remaining code issue. This review does not replace any enforced
GitHub review or check gate.
