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

## WinGet

- Source: https://github.com/microsoft/winget-cli
- Version: the description of its interface from 1.29.380
- License: MIT

```text
MIT License

Copyright (c) Microsoft Corporation. All rights reserved.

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

| File in PhUninstaller | What was taken | What changed |
|---|---|---|
| `crates/phu-platform/src/windows/winget_bindings.rs` | The names and forms of the interface, turned into Rust by `windows-bindgen` | Only the parts that are used, see `crates/phu-platform/winget.txt` |
| `crates/phu-platform/Microsoft.Management.Deployment.winmd` | The whole file, which the installer puts next to the program | Nothing |

## WebView2 loader

A small part of Microsoft that connects the window with WebView2. It is linked into the Windows app.

- Source: https://www.nuget.org/packages/Microsoft.Web.WebView2
- License: BSD-3-Clause

```text
Copyright (C) Microsoft Corporation. All rights reserved.

Redistribution and use in source and binary forms, with or without modification, are permitted
provided that the following conditions are met:

1. Redistributions of source code must retain the above copyright notice, this list of conditions
   and the following disclaimer.
2. Redistributions in binary form must reproduce the above copyright notice, this list of conditions
   and the following disclaimer in the documentation and/or other materials provided with the
   distribution.
3. The name of Microsoft Corporation, or the names of its contributors may not be used to endorse or
   promote products derived from this software without specific prior written permission.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS" AND ANY EXPRESS OR
IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND
FITNESS FOR A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT OWNER OR
CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL
DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY THEORY OF LIABILITY, WHETHER
IN CONTRACT, STRICT LIABILITY, OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF
THE USE OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
```

## Libraries

The programs contain the Rust standard library (https://github.com/rust-lang/rust, MIT or Apache-2.0, Copyright (c) The Rust Project Contributors).

`pnpm bundle` lists every other Rust crate and npm package in the app with the text of its license. The list is the file `THIRD-PARTY-LICENSES.txt`, which starts with this page. On Windows it is in the folder of the program, on macOS in `PhUninstaller.app/Contents/Resources`. `pnpm check` and `cargo deny check` fail on a license that is not on the allowed list in [docs/10-BUILD-AND-RELEASE.md](docs/10-BUILD-AND-RELEASE.md).
