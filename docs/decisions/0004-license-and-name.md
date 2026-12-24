# 0004: License and name

- **Date:** 2026-12-24
- **Status:** Proposed

## Context

The repository is public and had no license. The reference app is MIT. The owner's other desktop apps are MIT.

## Decision

MIT, `Copyright (c) 2026 Jahid Munshi`, the name used in Ph Reader. The app is called PhUninstaller, with the identifier `io.github.jahidmunshi99.phuninstaller` and the command `phu`.

## Consequences

- Others may use, change and sell the code, also in closed products.
- Code from the reference app can be adapted, with its notice kept.
- The identifier decides where settings are stored. Changing it after a release loses settings, so it is final from the first beta.
- Nobody has checked the name against trademarks yet. Do this before 1.0.

## Alternatives

| Alternative | Why not |
|---|---|
| GPL-3.0 | Would keep copies open, but differs from the other Ph apps |
| No license | Others could not legally use the code |
