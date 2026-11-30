# Version History

`VERSION` is intentionally machine-readable and current-only.

Current:
- `2026.10.10` (published security-maintenance release; annotated tag
  `v2026.10.10` resolves to
  `2d44a8056982c62abce2889fb7902c98ffdaae0d`)

Current published release:

| Release tag | Date | Status | Summary |
|---|---|---|---|
| `v2026.10.10` | 2026-10-25 | Published; signed/notarized ARM and Intel archives with verified anonymous public bytes. Production Homebrew delivery remains pending separate qualification and tap authority. | Consolidated security, reliability, telemetry, deadline-free release policy, TLS, and Tokio repairs. |

GitHub published the immutable release at `2026-10-25T04:17:08Z`:
https://github.com/fugamante/XSHELF/releases/tag/v2026.10.10. Its five assets
are the two signed/notarized archives, `SHA256SUMS`, and one sanitized Apple
notarization receipt per archive. All anonymous public downloads matched the
sealed inventory, and both native signed-archive lifecycle gates passed.

Published assets:

- `xshelf-2026.10.10-aarch64-apple-darwin.tar.gz`: `2a621c9dd3fc932ac380657f0153888c2c8a977a164726c1e0903bcede6e8e5b`
- `xshelf-2026.10.10-x86_64-apple-darwin.tar.gz`: `66999b0eac363095b029c76c712eba5737f2f79355133e56493dcff4896cf66c`
- Immutable packaged source: `2d44a8056982c62abce2889fb7902c98ffdaae0d`.

Previous published release:

| Release tag | Date | Status | Summary |
|---|---|---|---|
| `v2026.10.07` | 2026-10-07 | Published; signed/notarized ARM and Intel archives, verified public bytes and Homebrew archive delivery. No new bottle. | Consolidated maintenance/security fixes and independent release health. |

Published assets:

- `xshelf-2026.10.07-aarch64-apple-darwin.tar.gz`: `db276dab7662bfbc58ff79968b6c4e9bd3295456d66c858bc93758267ef0b5b1`
- `xshelf-2026.10.07-x86_64-apple-darwin.tar.gz`: `27af439a84495e6d68e127df5ba1dabaeaebe3593b28497b606abb246fc6686d`
- `SHA256SUMS`: `1b2ff930dd89ea35538ee571189d0bd7b29647c059e525660be609f26326ff9c`
- Sanitized Apple-notarization evidence is attached beside each archive.
- Immutable packaged source: `f3525c08f76d58dd441a19391277a6d2058e1dbc`.

Superseded unpublished candidate: `v2026.09.19`; its changes are included in
`v2026.10.07`. No September tag or publication is implied.

Historical tagged versions:

| Tag | Date | Summary |
|---|---|---|
| `v2026.08.29` | 2026-08-29 | Signed/notarized macOS archives; later August bottle distribution is retained in the tap history. |
| `v2026.08.25` | 2026-08-25 | Native macOS CLI packaging, deterministic archive provenance, and isolated Homebrew lifecycle validation. |
| `v2026.08.20` | 2026-08-20 | Phase XI capture-reduction reliability and linked-worktree Docker validation parity. |
| `v2026.08.12` | 2026-08-12 | Process cleanup and provider health reliability, cached integration portability, release-status validation, and JSON Schema dependency maintenance. |
| `v2026.07.27` | 2026-07-27 | Run-log relocation control, local-model registry integrity, and contract corpus reconciliation. |
| `v2026.06.29` | 2026-06-29 | XSHELF rename rollout, local-model substrate, token-compression wiring, HTTP adapter hardening, Docker compatibility bootstrap, and capture telemetry readiness. |
| `v2026.03.05` | 2026-03-05 | Phase V closure: contract version markers, compatibility policy, and hardening pass. |
| `v2026.02.21` | 2026-02-20 | Baseline release: schema extraction hardening, strict routing, bootstrap reliability. |
| `v2026.02.21-20260225T151634Z` | 2026-02-25 | Snapshot milestone: manuals/docs layout and migration hooks. |

Release links:
- https://github.com/fugamante/XSHELF/releases/tag/v2026.10.10
- https://github.com/fugamante/XSHELF/releases/tag/v2026.10.07
- https://github.com/fugamante/XSHELF/releases/tag/v2026.08.29
- https://github.com/fugamante/XSHELF/releases/tag/v2026.08.25
- https://github.com/fugamante/XSHELF/releases/tag/v2026.08.20
- https://github.com/fugamante/XSHELF/releases/tag/v2026.08.12
- https://github.com/fugamante/XSHELF/releases/tag/v2026.07.27
- https://github.com/fugamante/XSHELF/releases/tag/v2026.06.29
- https://github.com/fugamante/cx/releases/tag/v2026.03.05
- https://github.com/fugamante/cx/releases/tag/v2026.02.21
- https://github.com/fugamante/cx/releases/tag/v2026.02.21-20260225T151634Z
