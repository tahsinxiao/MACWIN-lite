# ADR-0004: Component evaluation gates and verdict labels

Status: Accepted (2026-12-23)

## Decision

Every third-party or MACWIN-built component is recorded in
`components/registry.toml` with one verdict:

- **ADOPT** — use as-is, pinned to a reviewed version.
- **MODIFY** — fork/patch under its license, with changes documented.
- **DEVELOP** — build our own because existing options fail requirements.
- **KEEP DEFAULT** — keep the Windows default component.
- **REJECT** — do not use; reason recorded.
- **UNDECIDED** — evaluation incomplete; not in any release manifest.

A component may enter a release manifest only when all gates pass:

1. Source and license inspected; attribution recorded in
   `docs/third-party-licenses.md`.
2. Windows compatibility verified by our own VM test, not only upstream claims.
3. RAM/CPU measured on target-class hardware (older i3/i5, 4–8 GB).
4. Install/uninstall and rollback verified.
5. No unreviewed remote code execution; downloads pinned and checksummed.
6. Security/recovery boundaries (ADR-0003) intact.

Discovery catalogs (e.g. Rustyard) are sources of candidates only. Listing
in a catalog is not evidence of safety, quality or suitability.
