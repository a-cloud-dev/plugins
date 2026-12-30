import { readFileSync } from 'node:fs'

const LISTS = { runfiles: 'files', docfiles: 'docs', srcfiles: 'sources', binfiles: null }

function blank() {
  return { depend: [], execute: [], files: [], docs: [], sources: [], licence: '', category: '', checksum: '', size: 0, revision: '' }
}

function put(found, key, value) {
  if (key === 'depend' || key === 'execute') found[key].push(value)
  else if (key === 'category' || key === 'revision') found[key] = value
  else if (key === 'containersize') found.size = Number(value)
  else if (key === 'containerchecksum') found.checksum = value
  else if (key === 'catalogue-license') found.licence = value
}

function one(block) {
  const found = blank()
  let list = null
  for (const line of block.split('\n')) {
    if (line.startsWith(' ')) {
      if (list) found[list].push(line.trim().split(' ')[0].replace(/^RELOC\//, '').replace(/^texmf-dist\//, ''))
      continue
    }
    const cut = line.indexOf(' ')
    const key = cut < 0 ? line : line.slice(0, cut)
    list = LISTS[key] ?? null
    put(found, key, line.slice(cut + 1))
  }
  return found
}

export function packagesOf(path) {
  const all = new Map()
  for (const block of readFileSync(path, 'utf8').split(/\n\n+/)) {
    const name = /^name (.+)$/m.exec(block)?.[1]
    if (name) all.set(name, one(block))
  }
  return all
}

export function wanted(all, roots, without) {
  const seen = new Set()
  const next = [...roots]
  while (next.length > 0) {
    const name = next.pop()
    if (seen.has(name) || without.has(name) || !all.has(name)) continue
    seen.add(name)
    next.push(...all.get(name).depend)
  }
  return [...seen].sort()
}
