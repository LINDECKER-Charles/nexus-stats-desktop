// Writes the license notices of every Rust crate and npm package that ships with the application.
// Usage: npm run licenses [-- <output file>]
import { execFileSync } from 'node:child_process';
import { mkdirSync, readdirSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';

const OUTPUT = process.argv[2] ?? 'target/third-party-licenses.txt';
const TARGETS = [
  'x86_64-pc-windows-msvc',
  'x86_64-unknown-linux-gnu',
  'x86_64-apple-darwin',
  'aarch64-apple-darwin',
];
const NOTICE = /^(licen[cs]e|copying|copyright|notice|unlicense)/i;
const RULE = '='.repeat(80);

function run(command, args) {
  // npm is a script on Windows: only a shell can start it. No argument comes from outside.
  const shell = process.platform === 'win32' && command === 'npm';
  return execFileSync(command, args, { encoding: 'utf8', maxBuffer: 2 ** 28, shell });
}

function noticesIn(folder) {
  return readdirSync(folder, { withFileTypes: true })
    .filter((entry) => entry.isFile() && NOTICE.test(entry.name))
    .map((entry) => readFileSync(join(folder, entry.name), 'utf8').replaceAll('\r\n', '\n').trim());
}

/** Crates reachable without development or build dependencies. */
function crates() {
  const filters = TARGETS.flatMap((target) => ['--filter-platform', target]);
  const metadata = JSON.parse(
    run('cargo', ['metadata', '--format-version', '1', '--locked', ...filters]),
  );
  const nodes = new Map(metadata.resolve.nodes.map((node) => [node.id, node]));
  const shipped = new Set(metadata.workspace_members);
  for (const id of shipped) {
    nodes
      .get(id)
      .deps.filter((dep) => dep.dep_kinds.some(({ kind }) => kind === null))
      .forEach((dep) => shipped.add(dep.pkg));
  }
  return metadata.packages
    .filter(({ id, source }) => source !== null && shipped.has(id))
    .map((crate) => ({ ...crate, folder: dirname(crate.manifest_path) }));
}

function npmPackages() {
  const [, ...folders] = run('npm', ['ls', '--omit=dev', '--all', '--parseable'])
    .split(/\r?\n/)
    .filter(Boolean);
  return [...new Set(folders)].map((folder) => ({
    ...JSON.parse(readFileSync(join(folder, 'package.json'), 'utf8')),
    folder,
  }));
}

function describe({ name, version, license, repository, folder }) {
  const link = typeof repository === 'string' ? repository : repository?.url;
  return {
    title: `${name} ${version} (${license ?? 'see below'})${link ? ` ${link}` : ''}`,
    text:
      noticesIn(folder).join('\n\n') || 'No license file in the package: see its license above.',
  };
}

const byText = new Map();
for (const { title, text } of [...crates(), ...npmPackages()].map(describe)) {
  byText.set(text, [...(byText.get(text) ?? []), title]);
}
const sections = [...byText]
  .map(([text, titles]) => `${titles.sort().join('\n')}\n\n${text}`)
  .sort();
const count = [...byText.values()].flat().length;

mkdirSync(dirname(OUTPUT), { recursive: true });
writeFileSync(
  OUTPUT,
  `Nexus Stats Desktop ships with the following third-party software.\n\n${[...sections, ''].join(`\n\n${RULE}\n\n`)}`,
);
console.log(`${count} packages, ${byText.size} distinct notices: ${OUTPUT}`);
