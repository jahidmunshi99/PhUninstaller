# 0002: Technology

- **Date:** 2026-12-24
- **Status:** Proposed

## Context

The app needs deep access to the system, a small download and an interface that one person can maintain. The owner's other desktop apps, Ph Reader and PhDeskAI, use Tauri 2, Rust and React.

## Decision

Tauri 2, Rust, React 19 with JavaScript, Vite, Tailwind CSS 4, React Aria Components, Zustand, Valibot, i18next, pnpm. JavaScript is typed with JSDoc and checked with `checkJs`.

## Consequences

- Knowledge and parts can be shared between the Ph apps.
- Rust handles paths, errors and administrator code more safely than a script language.
- JSDoc is wordier than TypeScript. Schemas at the border between interface and engine become more important.

## Alternatives

| Alternative | Why not |
|---|---|
| Electron | Much larger download. System code would still need native modules |
| .NET with WinUI | Very good on Windows, nothing for macOS |
| TypeScript | A good technical fit, and used by the reference app. The owner's newer projects use JavaScript only. Easy to change before Phase 1 |
