# Third-Party License and Attribution Registry

Every third-party component considered, adopted or shipped is recorded here.
No component ships in MACWIN Lite until its license is verified from the
component's own repository and its attribution requirements are met.

| Component | Source | License (as observed 2026-12-23) | Status | Attribution / obligations |
|---|---|---|---|---|
| WinUtil | github.com/ChrisTitusTech/winutil | MIT | Reference only; no code reused | If code is ever reused: retain copyright and MIT license text |
| WinRust | github.com/HuhDept/WinRust | Apache-2.0 and MIT license files both present — verify per component | Candidate, not adopted | Apache-2.0: retain notices, state changes; also respect the repository's AI-training refusal notice and reconcile it with the license before reuse |
| PixelPerch | github.com/Rover1218/PixelPerch | MIT | Candidate, not adopted | If adopted/modified: retain copyright and MIT license text |
| rustyfiles | github.com/gelenmedya/rustyfiles (provisional identification) | MIT per secondary sources — verify in repository | Candidate, identity unverified | Verify before any use; retain copyright and license text if adopted |
| Rustyard | rustyard.store | Catalog; listed apps keep their own licenses | Discovery only | Each adopted app recorded separately here |
| Microsoft Windows 11 | User's legitimate installation | Microsoft proprietary | Foundation OS, not redistributed | No Microsoft binaries, ISO or branding redistributed by this project |

## Rules

- Verify license from the component's own repository at the pinned version,
  not from catalogs or articles.
- Record the exact version/commit evaluated in `components/registry.toml`.
- Ship required license texts and notices with any distributed component.
- If a license is unclear or conflicting, the component stays UNDECIDED.
