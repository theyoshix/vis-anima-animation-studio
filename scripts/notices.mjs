// Writes src-tauri/notices.txt: the studio's license and those of
// everything the app is made with. It goes in the installer as licenses.txt.
import { execFileSync } from 'node:child_process';
import { existsSync, readFileSync, readdirSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = join(dirname(fileURLToPath(import.meta.url)), '..');
const native = join(root, 'src-tauri');
/** Each text once, with everything it belongs to. */
const texts = new Map();
const bare = [];

/**
 * Adds the license files in a package's folder.
 *
 * @param name - The package, as it should be listed.
 * @param dir - Its folder.
 * @returns Whether it had any.
 */
function add(name, dir) {
  const files = readdirSync(dir, { withFileTypes: true }).filter(
    (f) =>
      f.isFile() &&
      /^(licen[cs]e|copying|notice|copyright|unlicense)/i.test(f.name) &&
      /^[^.]*$|\.(txt|md)$|-[^.]*$/i.test(f.name),
  );
  for (const f of files) {
    const text = readFileSync(join(dir, f.name), 'utf8').replace(/\r\n/g, '\n').trim();
    texts.set(text, [...(texts.get(text) ?? []), name]);
  }
  return files.length > 0;
}

const seen = new Set();
/**
 * Adds what a package needs while it runs, and what those need in turn.
 *
 * @param dir - The package's folder.
 */
function addNeeds(dir) {
  const { dependencies = {} } = JSON.parse(readFileSync(join(dir, 'package.json'), 'utf8'));
  for (const name of Object.keys(dependencies)) {
    const at = [join(dir, 'node_modules', name), join(root, 'node_modules', name)].find(existsSync);
    if (!at) throw new Error(`${name} isn't installed: run npm install`);
    if (seen.has(at)) continue;
    seen.add(at);
    const its = JSON.parse(readFileSync(join(at, 'package.json'), 'utf8'));
    if (!add(`${name} ${its.version}`, at))
      bare.push(`${name} ${its.version}: ${its.license ?? 'see its page'}`);
    addNeeds(at);
  }
}

const meta = JSON.parse(
  execFileSync(
    'cargo',
    [
      'metadata',
      '--format-version',
      '1',
      '--locked',
      '--filter-platform',
      'x86_64-pc-windows-msvc',
    ],
    { cwd: native, maxBuffer: 1 << 28 },
  ),
);
for (const p of meta.packages) {
  if (!p.source || add(`${p.name} ${p.version}`, dirname(p.manifest_path))) continue;
  const by = p.authors.length ? `, by ${p.authors.join(', ')}` : '';
  const page = p.repository ?? `https://crates.io/crates/${p.name}`;
  bare.push(`${p.name} ${p.version}: ${p.license ?? 'see its page'}${by} (${page})`);
}
addNeeds(root);
// Python comes along, with its own licenses next to it. Run scripts/pack.mjs first.
const python = join(native, 'pack/python');
if (existsSync(python)) {
  add('Python', python);
  const site = join(python, 'Lib/site-packages');
  for (const d of readdirSync(site).filter((n) => n.endsWith('.dist-info'))) {
    const at = [join(site, d, 'licenses'), join(site, d)].find((p) => existsSync(p) && add(d.replace('.dist-info', '').replace('-', ' '), p));
    if (!at) throw new Error(`${d} has no license`);
  }
}

const line = `\n\n${'-'.repeat(78)}\n\n`;
writeFileSync(
  join(native, 'notices.txt'),
  [
    `Vis Anima Animation Studio\n\n${readFileSync(join(root, 'LICENSE'), 'utf8').trim()}`,
    'The studio is made with the following. Thank you, all of you.',
    ...[...texts].map(([text, who]) => `${[...new Set(who)].join(', ')}\n\n${text}`),
    `These came without a license file of their own:\n\n${bare.join('\n')}\n`,
  ].join(line),
);
console.log(`Licenses: ${texts.size} texts, ${bare.length} without one of their own`);
