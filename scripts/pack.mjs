// Puts together what the installer brings along, in src-tauri/pack: the characters, recipes, tools and guides that are in Git, and Python.
// Nothing that isn't in Git ever goes in. `node scripts/pack.mjs --no-python` leaves Python out, and then the app uses one that's on the PC.
import { execFileSync } from 'node:child_process'
import { createHash } from 'node:crypto'
import { cpSync, existsSync, mkdirSync, readdirSync, readFileSync, rmSync, statSync, writeFileSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { tmpdir } from 'node:os'
import { fileURLToPath } from 'node:url'

const HERE = join(dirname(fileURLToPath(import.meta.url)), '..'), TO = join(HERE, 'src-tauri/pack'), PY = join(TO, 'python')
/** Exactly these files. Anything else is refused. */
const PYTHON = [
  ['https://www.python.org/ftp/python/3.14.11/python-3.14.11-embed-amd64.zip', '52b9775fe08eb7344068fb2ea161482cd78fdccbbe921603271cd60aaaec5964', ''],
  ['https://files.pythonhosted.org/packages/48/1d/aeee1f52708337ff427aefb5b69e9eb32f78c03cae4bfdaa6c3740fe0d0a/numpy-2.6.0-cp314-cp314-win_amd64.whl', '5b527e3b2b601d6c9cd38ff18bdc06c8a78f22d79f2c691044d0e21302c57774', 'Lib/site-packages'],
  ['https://files.pythonhosted.org/packages/50/e2/7ad17747517e4c813dca78257d6bb593466f8231baf1384bc98d92745edb/pillow-13.0.0-cp314-cp314-win_amd64.whl', 'f7cbb7a64e7ec664775195e4f81923bc8a93d9451b963f844e59118f63147a7a', 'Lib/site-packages'],
]
const files = (d) => readdirSync(d).flatMap((n) => { const p = join(d, n); return statSync(p).isDirectory() ? files(p) : [p] })
const size = (d) => `${(files(d).reduce((n, f) => n + statSync(f).size, 0) / 1e6).toFixed(1)} MB`

rmSync(TO, { recursive: true, force: true })
const all = execFileSync('git', ['ls-files', '-z', 'characters', 'recipes', 'tools', 'docs', 'kit', 'poses'], { cwd: HERE, encoding: 'utf8' }).split('\0').filter((f) => f && !f.startsWith('docs/releases/'))
for (const f of all) { mkdirSync(dirname(join(TO, f)), { recursive: true }); cpSync(join(HERE, f), join(TO, f)) }
console.log(`Packed ${all.length} files, ${size(TO)}`)

if (!process.argv.includes('--no-python')) {
  mkdirSync(PY, { recursive: true })
  for (const [url, sum, to] of PYTHON) {
    const r = await fetch(url, { signal: AbortSignal.timeout(300_000) })
    if (!r.ok) throw new Error(`${url}: ${r.status}`)
    const b = Buffer.from(await r.arrayBuffer()), got = createHash('sha256').update(b).digest('hex')
    if (got !== sum) throw new Error(`${url} isn't the file it should be: ${got}`)
    const zip = join(tmpdir(), `studio-${process.pid}.zip`); writeFileSync(zip, b); mkdirSync(join(PY, to), { recursive: true })
    // Windows' own tar reads zips.
    execFileSync(join(process.env.SystemRoot, 'System32/tar.exe'), ['-xf', zip, '-C', join(PY, to)]); rmSync(zip)
    console.log(`Brought ${url.split('/').pop()}`)
  }
  // With this file, Python wouldn't find what's next to a script.
  for (const f of readdirSync(PY)) if (f.endsWith('._pth')) rmSync(join(PY, f))
  // What only people who build NumPy and Pillow need.
  for (const f of files(join(PY, 'Lib/site-packages'))) if (/\.(pyi|lib|a|h|pxd)$|[\\/]tests[\\/]/.test(f)) rmSync(f)
  const exe = join(PY, 'python.exe'), run = (...a) => execFileSync(exe, a, { encoding: 'utf8', env: { ...process.env, PYTHONHOME: '', PYTHONPATH: '' } }).trim()
  run('-m', 'compileall', '-q', '--invalidation-mode', 'unchecked-hash', join(PY, 'Lib/site-packages'))
  // It has to find NumPy, Pillow and a script's neighbor, and all of it in its own folder.
  const t = join(tmpdir(), `studio-try-${process.pid}`); mkdirSync(t); writeFileSync(join(t, 'neighbor.py'), 'ok = 1\n')
  writeFileSync(join(t, 'try.py'), 'import neighbor, sys, numpy, PIL, PIL._imaging, PIL._webp\nprint(sys.version.split()[0], numpy.__version__, PIL.__version__)\nprint(numpy.__file__)\n')
  const [says, at] = run('-B', join(t, 'try.py')).split(/\r?\n/); rmSync(t, { recursive: true })
  if (!at.toLowerCase().startsWith(PY.toLowerCase())) throw new Error(`It used another NumPy: ${at}`)
  console.log(`Python, NumPy and Pillow work: ${says}, ${size(PY)}`)
} else if (existsSync(PY)) throw new Error('Python is still there')
