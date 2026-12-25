/**
 * @file Writes the notices and licence texts of everything that ships with the app into one file,
 * which the installer puts next to the program. `pnpm bundle` runs it. It takes the target of this
 * computer, or the one that is given as an argument.
 */
import { execFileSync } from 'node:child_process';
import { mkdirSync, readdirSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

/**
 * @typedef {object} Library
 * @property {string} name Its name.
 * @property {string} version Its version.
 * @property {string} license SPDX expression.
 * @property {string} source Where its source code is.
 * @property {string} authors Who made it, empty if it does not say.
 * @property {string} folder Where its files are on this computer.
 */

const root = fileURLToPath(new URL('../../', import.meta.url));
const app = `${root}app/`;

/**
 * Runs a program and reads the JSON that it prints.
 *
 * @param {string} program Its name.
 * @param {string[]} args Its arguments.
 * @param {string} cwd Where it runs.
 * @returns {any} What it printed.
 */
function ask(program, args, cwd) {
  const shell = process.platform === 'win32' && program === 'pnpm';
  const options = { cwd, shell, maxBuffer: 256 * 1024 * 1024 };
  return JSON.parse(execFileSync(program, args, { ...options, encoding: 'utf8' }));
}

/**
 * Finds the crates that are compiled into the programs. Tools that only run during the build and
 * macros are not in them.
 *
 * @returns {Library[]} The crates.
 */
function crates() {
  const version = execFileSync('rustc', ['-vV'], { cwd: root, encoding: 'utf8' });
  const target = process.argv[2] ?? /^host: (\S+)$/m.exec(version)?.[1];
  if (!target) throw new Error('rustc does not name its target');
  const args = ['metadata', '--locked', '--format-version', '1', '--filter-platform', target];
  const { packages, resolve, workspace_members: own } = ask('cargo', args, root);
  /** @type {Map<string, any>} */
  const byId = new Map(packages.map((/** @type {any} */ item) => [item.id, item]));
  /** @type {Map<string, any>} */
  const nodes = new Map(resolve.nodes.map((/** @type {any} */ node) => [node.id, node]));
  const isMacro = (/** @type {string} */ id) =>
    byId.get(id).targets.some((/** @type {any} */ part) => part.kind.includes('proc-macro'));
  const found = new Set(own);
  for (const id of found) {
    nodes.get(id).deps.forEach((/** @type {any} */ { pkg, dep_kinds: kinds }) => {
      const isShipped = kinds.some((/** @type {any} */ { kind }) => kind === null);
      if (isShipped && !isMacro(pkg)) found.add(pkg);
    });
  }
  return [...found]
    .filter((id) => !own.includes(id))
    .map((id) => {
      const { name, version, license, repository, authors, manifest_path } = byId.get(id);
      const source = repository ?? `https://crates.io/crates/${name}/${version}`;
      const folder = dirname(manifest_path);
      return { name, version, license, source, authors: authors.join(', '), folder };
    });
}

/**
 * Finds the npm packages of the interface. Tailwind CSS is a tool, but a part of its styles ships.
 *
 * @returns {Library[]} The packages.
 */
function npmPackages() {
  const byLicense = ask('pnpm', ['licenses', 'list', '--prod', '--json'], app);
  const folders = Object.values(byLicense).flatMap((packages) =>
    packages.flatMap((/** @type {any} */ item) => item.paths),
  );
  return [...folders, `${app}node_modules/tailwindcss`].map((folder) => {
    const { name, version, license, homepage, author } = JSON.parse(
      readFileSync(join(folder, 'package.json'), 'utf8'),
    );
    const source = homepage ?? `https://www.npmjs.com/package/${name}`;
    return { name, version, license, source, authors: author?.name ?? author ?? '', folder };
  });
}

/**
 * Reads the licence files of a library.
 *
 * @param {Library} library The library.
 * @returns {string} Its texts, empty if it has none.
 */
function textsOf({ folder }) {
  return readdirSync(folder, { withFileTypes: true })
    .filter((entry) => entry.isFile() && /^(licen[cs]e|copying|notice|unlicense)/i.test(entry.name))
    .map((entry) => readFileSync(join(folder, entry.name), 'utf8').replaceAll('\r\n', '\n').trim())
    .join('\n\n');
}

const libraries = [...crates(), ...npmPackages()].sort((a, b) => a.name.localeCompare(b.name));
/** @type {Map<string, string[]>} */
const byText = new Map();
/** @type {string[]} */
const without = [];
for (const library of libraries) {
  const { name, version, license, source, authors } = library;
  const by = authors && `, by ${authors.replaceAll(/ *<[^>]*>/g, '')}`;
  const line = `${name} ${version} (${license})${by}\n  ${source}`;
  const text = textsOf(library);
  if (text) byText.set(text, [...(byText.get(text) ?? []), line]);
  else without.push(line);
}
const rule = `\n\n${'='.repeat(80)}\n\n`;
const parts = [
  readFileSync(`${root}THIRD_PARTY_NOTICES.md`, 'utf8').trim(),
  `The libraries in PhUninstaller, each with the text of its licence. All of them are used unchanged,\nand their source code is at the address below the name.`,
  ...[...byText].map(([text, lines]) => `${lines.join('\n')}\n\n${text}`),
];
if (without.length > 0) {
  const standard = readFileSync(`${app}scripts/standard-licenses.txt`, 'utf8').trim();
  parts.push(
    `These libraries name their licence but come without its text. The texts follow.\n\n${without.join('\n')}\n\n${standard}`,
  );
}
const folder = `${app}src-tauri/notices`;
mkdirSync(folder, { recursive: true });
writeFileSync(`${folder}/THIRD-PARTY-LICENSES.txt`, `${parts.join(rule)}\n`);
console.log(`Licences of ${libraries.length} libraries, ${without.length} without a text.`);
