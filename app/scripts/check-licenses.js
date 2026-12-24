/**
 * @file Stops when a package that ships with the app has a licence outside the approved list.
 * Tools that are only used for development are checked against a slightly longer list. The Rust
 * side is checked by `cargo deny` with `src-tauri/deny.toml`.
 */
import { execFileSync } from 'node:child_process';

const SHIPPED = ['MIT', 'ISC', 'Apache-2.0', 'BSD-2-Clause', 'BSD-3-Clause', '0BSD', 'Unlicense'];
const TOOLS = [
  ...SHIPPED,
  'MIT-0',
  'CC0-1.0',
  'CC-BY-3.0',
  'CC-BY-4.0',
  'BlueOak-1.0.0',
  'Python-2.0',
  'MPL-2.0',
];

/**
 * Tells if a licence expression is covered by a list. "A OR B" needs one, "A AND B" needs both.
 *
 * @param {string} expression SPDX expression from a package.
 * @param {string[]} approved Approved SPDX identifiers.
 * @returns {boolean} True when the expression is covered.
 */
export function isApproved(expression, approved) {
  const text = expression.replace(/[()]/g, '');
  if (text.includes(' AND ') && text.includes(' OR ')) return false;
  if (text.includes(' OR ')) return text.split(' OR ').some((id) => approved.includes(id.trim()));
  return text.split(' AND ').every((id) => approved.includes(id.trim()));
}

/**
 * Lists the packages of one group that are not covered.
 *
 * @param {'--prod' | '--dev'} group Which dependencies to look at.
 * @param {string[]} approved Approved SPDX identifiers.
 * @returns {string[]} One line for each problem.
 */
function findProblems(group, approved) {
  const output = execFileSync('pnpm', ['licenses', 'list', group, '--json'], {
    encoding: 'utf8',
    maxBuffer: 64 * 1024 * 1024,
    shell: process.platform === 'win32',
  });
  /** @type {Record<string, { name: string, versions: string[] }[]>} */
  const byLicense = JSON.parse(output);
  return Object.entries(byLicense)
    .filter(([license]) => !isApproved(license, approved))
    .flatMap(([license, packages]) =>
      packages.map((item) => `${item.name} ${item.versions.join(', ')}: ${license} (${group})`),
    );
}

if (import.meta.main ?? process.argv[1]?.endsWith('check-licenses.js')) {
  const problems = [...findProblems('--prod', SHIPPED), ...findProblems('--dev', TOOLS)];
  if (problems.length > 0) {
    console.error(`Licences that need a review first:\n${problems.join('\n')}`);
    process.exit(1);
  }
  console.log('All npm licences are on the approved list.');
}
