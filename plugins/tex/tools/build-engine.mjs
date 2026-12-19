import { execFileSync } from 'node:child_process'
import { createHash } from 'node:crypto'
import { mkdirSync, readFileSync, writeFileSync, existsSync } from 'node:fs'
import { fileURLToPath } from 'node:url'
import { join } from 'node:path'
import { build } from 'esbuild'

const root = fileURLToPath(new URL('../../../', import.meta.url))
const target = join(root, 'target/latex')
mkdirSync(target, { recursive: true })
const fetchArchive = (name, url, hash) => {
  const path = join(target, name)
  if (!existsSync(path)) execFileSync('curl', ['-fsSL', url, '-o', path])
  if (createHash('sha256').update(readFileSync(path)).digest('hex') !== hash) throw new Error('Archive checksum mismatch: ' + name)
  return path
}
const commit = '95397797f681e817c3a7c6d6aa847b0401226ea6'
const npm = fetchArchive('lsd-cat-tstex-0.1.0.tgz', 'https://registry.npmjs.org/@lsd-cat/tstex/-/tstex-0.1.0.tgz', '73ae2ea0197d559f88ab998f915c95cbc498f400b7155036117f4b3a23532953')
const source = fetchArchive('pinned.tar.gz', 'https://codeload.github.com/lsd-cat/tstex/tar.gz/' + commit, '5b663790f1d06e8969297adb1b07b7d1b561aaaf4a9cc5558d2d69a303d36b18')
mkdirSync(join(target, 'package'), { recursive: true })
execFileSync('tar', ['-xzf', npm, '-C', join(target, 'package'), '--strip-components=1'])
execFileSync('tar', ['-xzf', source, '-C', target, 'tstex-' + commit + '/bundles/minimal'])
execFileSync(process.execPath, [join(root, 'plugins/tex/tools/pack.mjs'), join(target, 'tstex-' + commit, 'bundles/minimal')], { stdio: 'inherit' })
await build({ entryPoints: [join(root, 'plugins/tex/tools/worker-entry.js')], bundle: true, platform: 'browser', format: 'iife', minify: true, outfile: join(target, 'worker.js') })
const worker = readFileSync(join(target, 'worker.js')).toString('base64')
const bundle = readFileSync(join(target, 'texmf.bin.gz')).toString('base64')
writeFileSync(join(target, 'embedded.ts'), 'export const workerBase64 = ' + JSON.stringify(worker) + '\nexport const bundleBase64 = ' + JSON.stringify(bundle) + '\n')
