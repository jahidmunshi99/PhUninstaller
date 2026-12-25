/**
 * @file Builds the helper for administrator rights and puts it where Tauri looks for programs that
 * go into the bundle. `pnpm bundle` runs it. Everything else works without the helper.
 */
import { execFileSync } from 'node:child_process';
import { copyFileSync, mkdirSync } from 'node:fs';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('../../', import.meta.url));
const end = process.platform === 'win32' ? '.exe' : '';
const options = ['rustc', '--locked', '--release', '-p', 'phu-helper'];
// A new Windows has no Visual C++ files, and the helper must start there too.
if (end) options.push('--', '-C', 'target-feature=+crt-static');
execFileSync('cargo', options, { cwd: root, stdio: 'inherit' });

const host = /^host: (\S+)$/m.exec(execFileSync('rustc', ['-vV'], { cwd: root, encoding: 'utf8' }));
if (!host) throw new Error('rustc does not name its target');
const folder = `${root}app/src-tauri/binaries`;
mkdirSync(folder, { recursive: true });
copyFileSync(`${root}target/release/phu-helper${end}`, `${folder}/phu-helper-${host[1]}${end}`);
