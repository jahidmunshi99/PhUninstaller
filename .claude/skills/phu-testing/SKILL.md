---
name: phu-testing
description: Use when writing, running or fixing tests in PhUninstaller, or when planning hand tests on Windows or macOS.
---

# Testing

Read first: `docs/09-TESTING.md`.

## Never touch real data

Every test gets its folders from a temporary folder. Before running a new test, read it and make sure that it cannot reach the real home folder, registry, bin or startup items. System tests that need the real bin run on CI machines or in a virtual machine.

## Choose the level

| You changed | Write |
|---|---|
| A rule or a parser | Unit test |
| A safety rule | Unit test and property test |
| Matching | A case in `tests/corpus/` |
| Bin, restore, helper | System test and a hand test |
| A command | Shared example for both sides |
| A screen | Vitest for states, Playwright for the flow |

## Steps

1. Write the test and see it fail for the right reason.
2. Make it pass.
3. Run the tests of the changed part, then the whole set once before the pull request.
4. Put hand tests in `docs/test-reports/`.

## Never

- Skip, loosen or delete a test to get a green result.
- Test only the good case.
- Say "tested on Windows" when only CI compiled it there.
