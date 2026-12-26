# Test reports

One file for each version, `<version>.md`, for tests that a person did by hand. The cases are in [09](../09-TESTING.md#hand-tests-in-a-virtual-machine). There is no report of a version yet. A test that only read is in [2026-12-25-windows-read-only.md](2026-12-25-windows-read-only.md).

Copy the part below. Write only what was really done. A case that was not tried stays in the list as "not tried".

```markdown
# PhUninstaller <version>

- File and its SHA-256:
- Date and tester:

## Windows 11, build <number>, <virtual machine or real computer>

| Case | App and version | What was done | Result |
|---|---|---|---|
| Install | | Warning of SmartScreen, prompt, start | |
| Inno Setup | | | |
| Update from the version before | | History and quarantine are still there | |
| Uninstall PhUninstaller with files in the quarantine | | It warns, and No keeps everything | |

## macOS <version>, <model>

| Case | App and version | What was done | Result |
|---|---|---|---|
| First start | | "Open Anyway" | |

## Not tried

## Problems found
```
