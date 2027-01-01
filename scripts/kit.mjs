// Brings Nocturne's guides for mascots here, with the scripts and the example they're about, exactly as they are. They're written there, so never change
// them in `kit`. `node scripts/kit.mjs` copies them again, and with --check it only says whether Nocturne has newer ones.
import { cpSync, existsSync, mkdirSync, readdirSync, readFileSync, statSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'

const HERE = join(dirname(fileURLToPath(import.meta.url)), '..'), FROM = process.env.NOCTURNE ?? join(HERE, '../Nocturne'), TO = join(HERE, 'kit')
/** One by one, so nothing private in those folders can ever come along. */
const ALL = ['LICENSE', 'docs/mascots.md', 'docs/pixel-mascots.md', 'docs/lunaris.md', 'docs/example-mascot/mascot.json', 'docs/example-mascot/play.html', 'docs/example-mascot/sitting.json', 'docs/example-mascot/sitting.webp',
  ...['portrait', 'sitting', 'eyes closed', 'happy'].map((n) => `docs/example-mascot/pictures/${n}.png`),
  'app/scripts/dots.py', 'app/scripts/sitting.py', 'app/scripts/mascot.py', 'app/scripts/idol.py', 'app/scripts/idol-export.py', 'app/src/luna/sitting.ts', 'app/src/theater/idol.ts',
  // What Lunaris's recipes are made from: the pictures Nocturne shows, which are public there too.
  ...['bare', 'candy', 'change', 'faces', 'nap', 'sitting', 'socks', 'star', 'stretch'].map((n) => `app/src/luna/lunaris-${n}.webp`), 'app/src/luna/lunaris-change.json', 'app/src/luna/lunaris-stretch.json',
  // How small Lunaris's outfits are finished. The pictures these need are private, and only come in her pack.
  ...['acts', 'bring', 'locked', 'outfit', 'outfit_next'].map((n) => `art/Outfits/${n}.py`)]
if (!existsSync(FROM)) { console.log('Nocturne isn’t on this PC, so the kit stays as it is'); process.exit(0) }
const same = (f) => existsSync(join(TO, f)) && readFileSync(join(FROM, f)).equals(readFileSync(join(TO, f)))
const old = ALL.filter((f) => !same(f))
const files = (d) => readdirSync(d).flatMap((n) => { const p = join(d, n); return statSync(p).isDirectory() ? files(p) : [p.slice(TO.length + 1).replaceAll('\\', '/')] })
const extra = existsSync(TO) ? files(TO).filter((f) => !ALL.includes(f)) : []
if (extra.length) console.log(`In kit, but not from Nocturne: ${extra.join(', ')}`)
if (process.argv.includes('--check')) {
  if (old.length) console.log(`Nocturne has newer guides. Run: npm run kit\n  ${old.join('\n  ')}`)
  process.exit(old.length || extra.length ? 1 : 0)
}
for (const f of old) { mkdirSync(dirname(join(TO, f)), { recursive: true }); cpSync(join(FROM, f), join(TO, f)) }
console.log(old.length ? `Copied ${old.length} of ${ALL.length}` : 'Nothing new')
