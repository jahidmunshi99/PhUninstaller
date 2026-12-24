/**
 * @file Stops when `package.json` has another version than `Cargo.toml`, where it is written by hand.
 */
import { readFileSync } from 'node:fs';

const cargo = readFileSync(new URL('../../Cargo.toml', import.meta.url), 'utf8');
const wanted = /\[workspace\.package\][^[]*?\nversion = "([^"]+)"/.exec(cargo)?.[1];
const { version } = JSON.parse(readFileSync(new URL('../package.json', import.meta.url), 'utf8'));
if (!wanted || version !== wanted) {
  console.error(`Cargo.toml says ${wanted}, package.json says ${version}.`);
  process.exit(1);
}
console.log(`Version ${version} everywhere.`);
