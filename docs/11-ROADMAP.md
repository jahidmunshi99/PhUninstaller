# 11. Roadmap

Each phase starts and ends with the owner's approval. Nothing that removes files is built before Phase 4, so the matching can first be judged on real computers without risk.

| Phase | Result | Removes files |
|---|---|---|
| 0 | Documents and skills | No |
| 1 | Empty app that builds on both systems, designs of the main screens | No |
| 2 | App list | No |
| 3 | Leftovers of an app, as a dry run | No |
| 4 | Uninstall, move, put back | **Yes** |
| 5 | Leftovers of removed apps, Cleanup | Yes |
| 6 | Startup, Extensions | Yes |
| 7 | Updates, installer, beta, 1.0 | Yes |
| 8 | Linux and further features | Yes |

## Phase 0: documents (done)

- [x] Review of the reference app
- [x] Product, architecture, safety, matching, platform, UI, test, release documents
- [x] Skills for AI coding agents
- [x] The owner approved Phase 1 on 2026-12-24, with Windows and macOS first

The other questions in [decisions](decisions/README.md) stay open. The proposals are used until the owner says otherwise.

## Phase 1: foundation (done)

- [x] Workspace, app window, side bar, settings, theme, English text file
- [x] Command and job structure with schemas on both sides
- [x] CI for Windows, macOS and Linux
- [x] Designs of Applications, Review, Result and History, in `app/designs/`
- [x] The owner has tried the test builds and reported on 2026-12-24 that everything is fine
- [x] The owner approved the designs on 2026-12-24
- [ ] The owner has chosen the icon. The one in the test builds is a placeholder

**Ends when:** an installer from CI starts on a clean Windows 11 and a clean Mac, and the owner approves the designs.

## Phase 2: app list, read-only (built)

Approved by the owner on 2026-12-24.

- [x] APP-01 to APP-05, SET-03, `phu list`, `phu info` are built
- [x] CI listed the apps of its Windows and macOS machines
- [ ] The list was compared on two real computers. One is done, with Windows 11, see the [report](test-reports/2026-12-25-windows-read-only.md). A Mac is open

**Ends when:** the list is compared with Windows Settings and the Applications folder on at least two real computers, and every difference is explained.

## Phase 3: dry run (built)

Approved by the owner on 2026-12-24.

- [x] Matching engine, test set, safety rules, review screen as a preview, `phu plan`: REM-01, REM-02
- [ ] The owner has checked the previews of at least 20 real apps. The owner approved Phase 4 before this check, so it stays open

Expert mode (SET-04) moved to Phase 5. It only decides about folders with an unknown owner, and those are not looked for before.

**Ends when:** no wrong tick in the test set, and the owner has checked the plans of at least 20 real apps.

## Phase 4: uninstall and put back (built)

Approved by the owner on 2026-12-25.

- [x] Journal, bin on both systems, quarantine, helper, History: APP-06 to APP-09, REM-03 to REM-06, HIS-01 to HIS-03, `phu remove`, `phu history`, `phu restore`
- [x] The questions of the safety review are answered in [05](05-SAFETY-MODEL.md)
- [ ] The hand tests, with the real administrator prompts
- [ ] The owner has decided if shortcuts on the desktop may be offered

**Ends when:** all hand tests in [09](09-TESTING.md) pass in virtual machines, everything that was moved was put back once, and the safety code has had its own review.

## Phase 5: leftovers and cleanup (built, not tested by the owner)

Started on 2026-12-25. The owner had no Windows computer at hand and asked to go on with the next work. They did not approve Phase 5 by its name.

- [x] LEF-01, LEF-02, SET-04, CLN-01 to CLN-04, `phu leftovers`, `phu cleanup`
- [x] The questions of the safety review are answered in [05](05-SAFETY-MODEL.md)
- [ ] The owner has seen the Leftovers and Cleanup screens
- [ ] The hand tests, and the comparison on two real computers. On the first one, with Windows 11, no folder of an installed app was listed outside Expert mode

**Ends when:** on two real computers no folder of an installed app is listed.

## Phase 6: startup and extensions (built, not tested by the owner)

Started on 2026-12-25, on the owner's earlier words to go on with the next work. They did not approve Phase 6 by its name.

- [x] STA-01 to STA-04, EXT-01 to EXT-03, `phu startup`, `phu extensions`
- [x] The questions of the safety review are answered in [05](05-SAFETY-MODEL.md)
- [ ] The owner has seen the Startup and Extensions screens
- [ ] The hand tests on two real computers

**Ends when:** the state agrees with the system's own tools after every switch.

## Phase 7: 1.0 (now)

Started on 2026-12-25 on its own branch, on the owner's earlier words to go on with the next work. They did not approve Phase 7 by its name. On 2026-12-26 they asked for the release and chose the number 1.0.0, knowing that removing an app was not tried on a real computer yet.

- [x] UPD-01, UPD-02, `phu updates`, and SET-02 with updates in one click, see [decision 0009](decisions/0009-updates-with-one-click.md)
- [x] The questions of the safety review are answered in [05](05-SAFETY-MODEL.md)
- [x] The installer brings the license texts, and its uninstaller warns about the quarantine
- [x] Release workflow that makes a draft, [user guide](13-USER-GUIDE.md), form for [test reports](test-reports/README.md)
- [ ] The owner has seen the Updates screen
- [ ] The hand tests of all phases on both systems
- [x] The owner has decided for updates with one click
- [ ] The owner has decided about signing and the icon
- [x] The owner has agreed to 1.0.0, without a beta
- [x] 1.0.0 is published, on 2026-12-31

**Ends when:** the release steps in [10](10-BUILD-AND-RELEASE.md) are done and no known bug can lose files.

## Phase 8 and later

- Linux: app list, then package removal, one package manager at a time
- Bangla interface
- Further features from [12](12-ADDING-FEATURES.md)

The owner's features can move to an earlier phase. A feature that removes files cannot come before Phase 4.
