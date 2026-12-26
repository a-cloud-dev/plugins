import { mkdirSync, readFileSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'
import { gzipSync } from 'node:zlib'

const [, , packages, target] = process.argv
const LISTS = { danish: 'da', dutch: 'nl', french: 'fr', polish: 'pl', portuguese: 'pt-pt', brazilian: 'pt', spanish: 'es' }

function cleaned(affixes, words) {
  if (!/^FLAG num/m.test(affixes)) return words
  return words
    .split('\n')
    .map((line) => {
      const [entry, ...rest] = line.split(/(?=[ \t])/)
      const at = entry.lastIndexOf('/')
      const isPlain = at > 0 && entry[at - 1] !== '\\' && !/^[\d,]+$/.test(entry.slice(at + 1))
      return isPlain ? entry.replaceAll('/', '\\/') + rest.join('') : line
    })
    .join('\n')
}

mkdirSync(target, { recursive: true })
for (const [name, language] of Object.entries(LISTS)) {
  const read = (file) => readFileSync(join(packages, `dictionary-${language}`, file), 'utf8').replace(/^\uFEFF/, '')
  const affixes = Buffer.from(read('index.aff'))
  const words = Buffer.from(cleaned(affixes.toString(), read('index.dic')))
  const length = Buffer.alloc(4)
  length.writeUInt32LE(affixes.length)
  const packed = gzipSync(Buffer.concat([length, affixes, words]), { level: 9 })
  packed[9] = 255
  writeFileSync(join(target, `${name}.dat`), packed)
  process.stdout.write(`${name} ${packed.length}\n`)
}
