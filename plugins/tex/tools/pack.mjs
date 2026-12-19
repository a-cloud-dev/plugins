import { readdirSync, readFileSync, writeFileSync } from 'node:fs'
import { join, relative } from 'node:path'
import { gzipSync } from 'node:zlib'
const root = process.argv[2]
const entries = {}
const chunks = []
let offset = 0
function walk(dir) {
  for (const entry of readdirSync(dir, { withFileTypes: true })) {
    const path = join(dir, entry.name)
    if (entry.isDirectory()) walk(path)
    else {
      const bytes = readFileSync(path)
      entries[relative(root, path)] = [offset, bytes.length]
      chunks.push(bytes)
      offset += bytes.length
    }
  }
}
walk(root)
const header = Buffer.from(JSON.stringify(entries))
const size = Buffer.alloc(4)
size.writeUInt32LE(header.length)
writeFileSync(new URL('../../../target/latex/texmf.bin.gz', import.meta.url), gzipSync(Buffer.concat([size, header, ...chunks]), { level: 9 }))
