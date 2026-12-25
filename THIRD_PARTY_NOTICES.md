# Third-party notices

## BHUninstaller

PhUninstaller follows the features and several design ideas of BHUninstaller, and may adapt parts of its source code.

- Source: https://github.com/wpexpertinbd/BHUninstaller
- Version reviewed: v0.2.12, commit `0d2dba4`
- License: MIT

Its license text must stay in this file, and must ship with the app, for as long as any adapted code is present:

```text
MIT License

Copyright (c) 2026 Benjamin Biswas (BiswasHost)

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```

### Adapted code

| File in PhUninstaller | Taken from | What changed |
|---|---|---|
| None yet | | |

Add a row in the same pull request that brings adapted code in. Put this line at the top of the adapted file:

```text
Portions adapted from BHUninstaller, Copyright (c) 2026 Benjamin Biswas (BiswasHost), MIT License.
```

## trash

- Source: https://github.com/Byron/trash-rs
- Version: 5.4.2
- License: MIT

```text
Copyright 2019 Artúr Barnabás Kovács

Permission is hereby granted, free of charge, to any person obtaining a copy of this software and
associated documentation files (the "Software"), to deal in the Software without restriction,
including without limitation the rights to use, copy, modify, merge, publish, distribute,
sublicense, and/or sell copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all copies or
substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT
NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND
NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM,
DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT
OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.
```

| File in PhUninstaller | What was taken | What changed |
|---|---|---|
| `crates/phu-platform/src/windows/changes.rs` | The way to call `ITransferSource::RecycleItem`, so that Windows never deletes instead | Written anew for one item, returns the new place |

## Libraries

None yet. From Phase 1 the build lists every Rust crate and npm package with its license, and the check fails on a license that is not on the allowed list in [docs/10-BUILD-AND-RELEASE.md](docs/10-BUILD-AND-RELEASE.md).
