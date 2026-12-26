# 0003: Platforms

- **Date:** 2026-12-24
- **Status:** Accepted by the owner on 2026-12-24

## Context

The reference app supports three systems and says that Windows and Linux are only partly tested. Each system needs its own removal code and hand tests. Ph Reader is tested by hand on Windows 11 and on a Mac with Apple silicon.

## Decision

1.0 supports Windows 11 x64 and macOS 15 or later on Apple silicon. The engine is compiled and tested on Linux in CI from Phase 1. Linux packages follow after 1.0.

## Consequences

- Both systems of 1.0 can be tested by hand.
- Linux users wait. The structure stays ready for them.
- Windows 10, Windows on ARM and Intel Macs may work but are not promised.

## Alternatives

| Alternative | Why not |
|---|---|
| Windows only | Quicker, but macOS problems would appear late |
| All three at once | Three sets of removal code before the first one is proven |
